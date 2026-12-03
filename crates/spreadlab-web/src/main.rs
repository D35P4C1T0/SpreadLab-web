mod ui;

use axum::{
    extract::{Form, Path, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use clap::{Parser, Subcommand};
use serde::{de, de::DeserializeOwned, Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use spreadlab_rs::{api, data::ChampionsData};
use std::{
    collections::{BTreeSet, HashMap},
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
};
use thiserror::Error;
use tokio::net::TcpListener;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tower_http::{compression::CompressionLayer, services::ServeDir, trace::TraceLayer};
#[cfg(debug_assertions)]
use tower_livereload::{LiveReloadLayer, Reloader};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Parser)]
#[command(name = "spreadlab-web")]
#[command(about = "Dedicated SpreadLab WebUI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, env = "PORT", default_value_t = 3000)]
        port: u16,
    },
}

const UPSTREAM_SPRITE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Clone)]
struct AppState {
    data: Arc<ChampionsData>,
    admission: Arc<Admission>,
    http: reqwest::Client,
}

impl AppState {
    fn new(data: Arc<ChampionsData>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(UPSTREAM_SPRITE_TIMEOUT)
            .build()
            .expect("build HTTP client");
        Self {
            data,
            admission: Arc::new(Admission::new()),
            http,
        }
    }
}

/// Which blocking compute lane a request belongs to.
///
/// The optimizer lane covers the survival, sequence, KO and optimization
/// searches. Plain damage keeps its own lane so a cheap damage preview stays
/// available while a long optimizer job occupies the other lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ComputeLane {
    Damage,
    Optimizer,
}

impl ComputeLane {
    fn label(self) -> &'static str {
        match self {
            ComputeLane::Damage => "damage",
            ComputeLane::Optimizer => "optimizer",
        }
    }
}

/// Process-wide, fail-fast admission slots for blocking CPU work.
///
/// Each lane is bounded to a single concurrent job. A request that finds its
/// lane occupied is rejected immediately instead of queuing behind the running
/// job, which keeps abandoned or superseded work from piling up.
struct Admission {
    damage: Arc<Semaphore>,
    optimizer: Arc<Semaphore>,
}

impl Admission {
    const SLOTS_PER_LANE: usize = 1;

    fn new() -> Self {
        Self {
            damage: Arc::new(Semaphore::new(Self::SLOTS_PER_LANE)),
            optimizer: Arc::new(Semaphore::new(Self::SLOTS_PER_LANE)),
        }
    }

    fn lane(&self, lane: ComputeLane) -> &Arc<Semaphore> {
        match lane {
            ComputeLane::Damage => &self.damage,
            ComputeLane::Optimizer => &self.optimizer,
        }
    }

    fn try_acquire(&self, lane: ComputeLane) -> Result<OwnedSemaphorePermit, WebError> {
        self.lane(lane)
            .clone()
            .try_acquire_owned()
            .map_err(|_| WebError::Busy(lane.label()))
    }
}

const TRANSPARENT_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 0, 1, 0, 0, 5, 0, 1, 13, 10,
    45, 180, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[derive(Debug, Error)]
enum WebError {
    #[error(transparent)]
    Api(#[from] api::ApiError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("task failed: {0}")]
    Join(#[from] tokio::task::JoinError),
    #[error("invalid sprite name: {0}")]
    InvalidSprite(String),
    #[error("sprite not found: {0}")]
    NotFound(String),
    #[error("asset error: {0}")]
    Asset(String),
    #[error("Server is busy; another {0} calculation is already running. Retry in a moment.")]
    Busy(&'static str),
}

impl IntoResponse for WebError {
    fn into_response(self) -> Response {
        let status = match self {
            WebError::Api(api::ApiError::Showdown(_)) => StatusCode::BAD_REQUEST,
            WebError::Api(api::ApiError::Optimize(_)) => StatusCode::BAD_REQUEST,
            WebError::Json(_) => StatusCode::BAD_REQUEST,
            WebError::InvalidSprite(_) => StatusCode::BAD_REQUEST,
            WebError::NotFound(_) => StatusCode::NOT_FOUND,
            WebError::Busy(_) => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(json!({ "error": self.to_string() }))).into_response()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "spreadlab_web=info,tower_http=info,axum=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    match Cli::parse().command {
        Command::Serve { host, port } => serve(host, port).await,
    }
}

async fn serve(host: String, port: u16) -> anyhow::Result<()> {
    let data = Arc::new(ChampionsData::load()?);
    let state = AppState::new(data);
    let assets = ServeDir::new("crates/spreadlab-web/assets");
    let app = Router::new()
        .route("/healthz", get(|| async { StatusCode::NO_CONTENT }))
        .route("/", get(page_damage))
        .route("/damage", get(page_damage).post(form_damage))
        .route("/survive", get(page_survive).post(form_survive))
        .route("/sequence", get(page_sequence).post(form_sequence))
        .route("/ko", get(page_ko).post(form_ko))
        .route("/optimize", get(page_optimize).post(form_optimize))
        .route("/api/meta", get(api_meta))
        .route("/api/damage", post(web_damage))
        .route("/api/survive", post(web_survive))
        .route("/api/survive-sequence", post(web_sequence))
        .route("/api/ko", post(web_ko))
        .route("/api/optimize/defensive", post(web_optimize_defensive))
        .route("/api/optimize/offensive", post(web_optimize_offensive))
        .route("/api/sprite/:name", get(api_sprite))
        .route("/api/item-sprite/:name", get(api_item_sprite))
        .route("/api/move-types", get(api_move_types))
        .route("/api/pokemon-list", get(api_pokemon_list))
        .route("/api/item-list", get(api_item_list))
        .route("/api/species-types", get(api_species_types))
        .route("/api/species-abilities", get(api_species_abilities))
        .route("/api/unsupported-items", get(api_unsupported_items))
        .nest_service("/assets", assets)
        .layer(middleware::from_fn(cache_policy))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    #[cfg(debug_assertions)]
    let app = {
        let live_reload = LiveReloadLayer::new();
        watch_dev_assets(live_reload.reloader());
        tracing::info!("development live reload enabled");
        app.layer(live_reload)
    };

    // Outside live reload so debug HTML is compressed after script injection.
    let app = app.layer(CompressionLayer::new());
    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("serving SpreadLab WebUI at http://{addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal()?)
        .await?;
    Ok(())
}

async fn cache_policy(request: Request, next: Next) -> Response {
    let readable = matches!(*request.method(), Method::GET | Method::HEAD);
    let path = request.uri().path().to_owned();
    let versioned = request.uri().query().is_some_and(|query| {
        query
            .split('&')
            .any(|part| part.starts_with("v=") && part.len() > 2)
    });
    let mut response = next.run(request).await;
    let cacheable_status =
        response.status().is_success() || response.status() == StatusCode::NOT_MODIFIED;
    let policy = if !readable || !cacheable_status {
        Some("no-store")
    } else if response.headers().contains_key(header::CACHE_CONTROL) {
        None // Sprite handlers already set a seven-day cache lifetime.
    } else if cfg!(debug_assertions) {
        Some("no-cache")
    } else if path.starts_with("/assets/") {
        Some(if versioned {
            "public, max-age=31536000, immutable"
        } else {
            "public, max-age=86400"
        })
    } else if path.starts_with("/api/") {
        Some("public, max-age=300")
    } else if matches!(
        path.as_str(),
        "/" | "/damage" | "/survive" | "/sequence" | "/ko" | "/optimize"
    ) {
        Some("public, max-age=60")
    } else {
        Some("no-store")
    };
    if let Some(policy) = policy {
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(policy));
    }
    response
}

// Register SIGTERM before serving so deployment restarts drain active requests.
fn shutdown_signal() -> std::io::Result<impl std::future::Future<Output = ()>> {
    #[cfg(unix)]
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;

    Ok(async move {
        let termination = async {
            #[cfg(unix)]
            terminate.recv().await;
            #[cfg(not(unix))]
            std::future::pending::<()>().await;
        };
        tokio::select! {
            result = tokio::signal::ctrl_c() => {
                if let Err(error) = result {
                    tracing::error!(%error, "failed to listen for Ctrl-C");
                }
            }
            _ = termination => {}
        }
        tracing::info!("shutdown requested; draining active requests");
    })
}

#[cfg(debug_assertions)]
fn watch_dev_assets(reloader: Reloader) {
    const WATCHED_ASSETS: &[&str] = &[
        "crates/spreadlab-web/assets/app.css",
        "crates/spreadlab-web/assets/app.js",
        "crates/spreadlab-web/assets/setdex_ncp-g10.js",
        "crates/spreadlab-web/assets/common-sets.js",
    ];
    tokio::spawn(async move {
        let mut previous = dev_asset_versions(WATCHED_ASSETS).await;
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(350));
        loop {
            interval.tick().await;
            let current = dev_asset_versions(WATCHED_ASSETS).await;
            if current != previous {
                previous = current;
                reloader.reload();
            }
        }
    });
}

#[cfg(debug_assertions)]
async fn dev_asset_versions(paths: &[&str]) -> Vec<Option<(std::time::SystemTime, u64)>> {
    let mut versions = Vec::with_capacity(paths.len());
    for path in paths {
        versions.push(
            tokio::fs::metadata(path)
                .await
                .ok()
                .and_then(|metadata| Some((metadata.modified().ok()?, metadata.len()))),
        );
    }
    versions
}

fn has_unsafe_path_chars(name: &str) -> bool {
    name.contains('/') || name.contains('\\') || name.contains('\0') || name.contains("..")
}

fn is_valid_sprite_slug(slug: &str) -> bool {
    !slug.is_empty()
        && !slug.starts_with('-')
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn resolve_pokemon_sprite_target(
    data: &ChampionsData,
    name: &str,
) -> Result<Option<(String, String)>, WebError> {
    if name == "__missingno" {
        return Ok(None);
    }
    if has_unsafe_path_chars(name) {
        return Err(WebError::InvalidSprite(name.to_owned()));
    }
    let species = data
        .species(name)
        .map_err(|_| WebError::NotFound(name.to_owned()))?;
    let slug = showdown_sprite_slug(&species.display_name);
    if !is_valid_sprite_slug(&slug) {
        return Err(WebError::InvalidSprite(name.to_owned()));
    }
    let fallback_slug = pokeapi_slug(&sprite_slug(&species.display_name));
    Ok(Some((slug, fallback_slug)))
}

fn resolve_item_sprite_slug(name: &str) -> Result<Option<String>, WebError> {
    if has_unsafe_path_chars(name) {
        return Err(WebError::InvalidSprite(name.to_owned()));
    }
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    let allowed = trimmed.eq_ignore_ascii_case("Energy Root")
        || spreadlab_rs::data::parse_item(trimmed).is_ok();
    if !allowed {
        return Err(WebError::NotFound(name.to_owned()));
    }
    let slug = item_slug(trimmed);
    if !is_valid_sprite_slug(&slug) {
        return Err(WebError::InvalidSprite(name.to_owned()));
    }
    Ok(Some(slug))
}

async fn write_cache_file_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::other("cache path has no parent directory"))?;
    tokio::fs::create_dir_all(parent).await?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| std::io::Error::other("invalid cache file name"))?;
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_path = parent.join(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));
    if let Err(error) = tokio::fs::write(&tmp_path, bytes).await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(error);
    }
    if let Err(error) = tokio::fs::rename(&tmp_path, path).await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(error);
    }
    Ok(())
}

fn sprite_response(bytes: Vec<u8>, content_type: HeaderValue) -> (HeaderMap, Vec<u8>) {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, content_type);
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=604800"),
    );
    (headers, bytes)
}

async fn api_sprite(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, WebError> {
    let Some((slug, fallback_slug)) = resolve_pokemon_sprite_target(&state.data, &name)? else {
        return Ok(sprite_response(
            MISSINGNO_GEN3.to_vec(),
            HeaderValue::from_static("image/png"),
        ));
    };
    let path = PathBuf::from("crates/spreadlab-web/assets/sprites-static/showdown-gen5")
        .join(format!("{slug}.img"));
    if tokio::fs::metadata(&path).await.is_err() {
        let bytes = match fetch_showdown_sprite(&state.http, &slug).await {
            Some(bytes) => bytes,
            None => fetch_pokeapi_sprite(&state.http, &fallback_slug)
                .await
                .unwrap_or_else(|| MISSINGNO_GEN3.to_vec()),
        };
        write_cache_file_atomic(&path, &bytes)
            .await
            .map_err(|error| WebError::Asset(error.to_string()))?;
    }
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|error| WebError::Asset(error.to_string()))?;
    let content_type = pokemon_sprite_content_type(&bytes);
    Ok(sprite_response(bytes, content_type))
}

const MISSINGNO_GEN3: &[u8] = include_bytes!("../assets/fallbacks/missingno-gen3.png");

async fn fetch_showdown_sprite(client: &reqwest::Client, slug: &str) -> Option<Vec<u8>> {
    let response = client
        .get(format!(
            "https://play.pokemonshowdown.com/sprites/gen5/{slug}.png"
        ))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.bytes().await.ok().map(|bytes| bytes.to_vec())
}

async fn fetch_pokeapi_sprite(client: &reqwest::Client, slug: &str) -> Option<Vec<u8>> {
    let response = client
        .get(format!("https://pokeapi.co/api/v2/pokemon/{slug}"))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let details = response.json::<Value>().await.ok()?;
    let sprite_url = details
        .pointer("/sprites/front_default")
        .and_then(Value::as_str)
        .or_else(|| {
            details
                .pointer("/sprites/versions/generation-viii/icons/front_default")
                .and_then(Value::as_str)
        })
        .or_else(|| {
            details
                .pointer("/sprites/other/official-artwork/front_default")
                .and_then(Value::as_str)
        })?;
    let sprite_response = client.get(sprite_url).send().await.ok()?;
    if !sprite_response.status().is_success() {
        return None;
    }
    sprite_response
        .bytes()
        .await
        .ok()
        .map(|bytes| bytes.to_vec())
}

fn pokemon_sprite_content_type(bytes: &[u8]) -> HeaderValue {
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        HeaderValue::from_static("image/gif")
    } else {
        HeaderValue::from_static("image/png")
    }
}

async fn api_item_sprite(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, WebError> {
    let Some(slug) = resolve_item_sprite_slug(&name)? else {
        return Ok(sprite_response(
            TRANSPARENT_PNG.to_vec(),
            HeaderValue::from_static("image/png"),
        ));
    };
    let path =
        PathBuf::from("crates/spreadlab-web/assets/item-sprites").join(format!("{slug}.png"));
    let stale_empty_fallback = tokio::fs::metadata(&path)
        .await
        .map(|metadata| metadata.len() <= TRANSPARENT_PNG.len() as u64)
        .unwrap_or(true);
    if stale_empty_fallback {
        let bytes = fetch_item_sprite(&state.http, &slug).await;
        write_cache_file_atomic(&path, &bytes)
            .await
            .map_err(|error| WebError::Asset(error.to_string()))?;
    }
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|error| WebError::Asset(error.to_string()))?;
    Ok(sprite_response(
        bytes,
        HeaderValue::from_static("image/png"),
    ))
}

async fn fetch_item_sprite(client: &reqwest::Client, slug: &str) -> Vec<u8> {
    let Ok(response) = client
        .get(format!("https://pokeapi.co/api/v2/item/{slug}"))
        .send()
        .await
    else {
        return TRANSPARENT_PNG.to_vec();
    };
    if !response.status().is_success() {
        return MISSINGNO_GEN3.to_vec();
    }
    let Ok(details) = response.json::<Value>().await else {
        return MISSINGNO_GEN3.to_vec();
    };
    let Some(sprite_url) = details.pointer("/sprites/default").and_then(Value::as_str) else {
        return MISSINGNO_GEN3.to_vec();
    };
    let Ok(response) = client.get(sprite_url).send().await else {
        return MISSINGNO_GEN3.to_vec();
    };
    if !response.status().is_success() {
        return MISSINGNO_GEN3.to_vec();
    }
    match response.bytes().await {
        Ok(bytes) => bytes.to_vec(),
        Err(_) => MISSINGNO_GEN3.to_vec(),
    }
}

async fn page_damage() -> Html<String> {
    Html(ui::render(ui::Mode::Damage, None))
}

async fn page_survive() -> Html<String> {
    Html(ui::render(ui::Mode::Survive, None))
}

async fn page_sequence() -> Html<String> {
    Html(ui::render(ui::Mode::Sequence, None))
}

async fn page_ko() -> Html<String> {
    Html(ui::render(ui::Mode::Ko, None))
}

async fn page_optimize() -> Html<String> {
    Html(ui::render(ui::Mode::Optimize, None))
}

async fn api_meta(State(state): State<AppState>) -> Result<Json<api::MetadataResponse>, WebError> {
    let data = state.data.clone();
    let response = tokio::task::spawn_blocking(move || {
        let mut response = api::MetadataResponse {
            species: data.species_names().map(str::to_owned).collect(),
            regulation: data.regulation_m_d_names().map(str::to_owned).collect(),
            items: pokemon_champions_item_names().map(str::to_owned).collect(),
            abilities: data.ability_names().map(str::to_owned).collect(),
            moves: data.move_names().map(str::to_owned).collect(),
        };
        response.species.sort();
        response.species.dedup();
        response.regulation.sort();
        response.regulation.dedup();
        response.items.sort();
        response.items.dedup();
        response.abilities.sort();
        response.abilities.dedup();
        response.moves.sort();
        response.moves.dedup();
        response
    })
    .await?;
    Ok(Json(response))
}

async fn api_move_types(State(state): State<AppState>) -> Json<HashMap<String, String>> {
    let data = state.data.clone();
    let map = data
        .move_names()
        .filter_map(|name| {
            data.move_data(name)
                .ok()
                .map(|move_| (move_.name.clone(), move_.type_name.clone()))
        })
        .collect();
    Json(map)
}

async fn api_pokemon_list(State(state): State<AppState>) -> Json<Vec<String>> {
    let names = state
        .data
        .species_names()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    Json(names.into_iter().collect())
}

async fn api_item_list(State(_state): State<AppState>) -> Json<Vec<String>> {
    let mut names = pokemon_champions_item_names()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    names.insert("None".to_owned());
    Json(names.into_iter().collect())
}

async fn api_species_types(State(state): State<AppState>) -> Json<HashMap<String, Vec<String>>> {
    let data = state.data.clone();
    let map = data
        .species_names()
        .filter_map(|name| {
            data.species(name).ok().map(|species| {
                let mut types = species.types.clone();
                types.dedup();
                (name.to_owned(), types)
            })
        })
        .collect();
    Json(map)
}

async fn api_species_abilities() -> Json<HashMap<String, Vec<String>>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct SpeciesAbility {
        name: String,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct SpeciesEntry {
        display_name: String,
        #[serde(default)]
        abilities: Vec<SpeciesAbility>,
    }
    #[derive(Deserialize)]
    struct ChampionsDataJson {
        species: Vec<SpeciesEntry>,
    }

    let parsed: ChampionsDataJson = serde_json::from_str(damage_calc::data::CHAMPIONS_DATA_JSON)
        .unwrap_or(ChampionsDataJson { species: vec![] });
    let mut map: HashMap<String, Vec<String>> = parsed
        .species
        .into_iter()
        .map(|species| {
            let mut abilities = species
                .abilities
                .into_iter()
                .map(|ability| ability.name)
                .collect::<Vec<_>>();
            abilities.dedup();
            // Presets can omit an ability when they use the reference species default.
            // Put that default first so browser imports do not select a different one.
            if let Some(reference) =
                damage_calc::data::champions::champions_reference_species(&species.display_name)
            {
                abilities.sort_by_key(|name| {
                    spreadlab_rs::data::parse_ability(name).ok() != Some(reference.default_ability)
                });
            }
            (species.display_name, abilities)
        })
        .collect();
    // Preserve reference aliases used in preset files (for example Indeedee-F).
    // Their competitive defaults can differ from the canonical species' first ability.
    for species in damage_calc::data::champions::CHAMPIONS_REFERENCE_SPECIES {
        if let Some((name, _)) = damage_calc::data::champions::CHAMPIONS_REFERENCE_ABILITY_VALUES
            .iter()
            .find(|(_, ability)| *ability == species.default_ability)
        {
            let abilities = map.entry(species.name.to_owned()).or_default();
            if let Some(pos) = abilities.iter().position(|ability| {
                spreadlab_rs::data::parse_ability(ability).ok() == Some(species.default_ability)
            }) {
                let canonical = abilities.remove(pos);
                abilities.insert(0, canonical);
            } else {
                abilities.insert(0, (*name).to_owned());
            }
        }
    }
    Json(map)
}

async fn api_unsupported_items(State(state): State<AppState>) -> Json<Vec<String>> {
    Json(unsupported_item_names(&state.data))
}

fn unsupported_item_names(data: &ChampionsData) -> Vec<String> {
    let _ = data;
    let mut items = pokemon_champions_item_names()
        .filter(|item| spreadlab_rs::data::parse_item(item).is_err())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    items.sort();
    items
}

fn pokemon_champions_item_names() -> impl Iterator<Item = &'static str> {
    spreadlab_rs::data::POKEMON_CHAMPIONS_ITEMS.iter().copied()
}

// Keep UI ability toggles outside Showdown text. The library still accepts its
// legacy annotation, so translate explicit JSON overrides at the HTTP boundary.
struct WebCalculation<T>(T);

impl<'de, T: DeserializeOwned> Deserialize<'de> for WebCalculation<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut value = Value::deserialize(deserializer)?;
        apply_ability_overrides(&mut value).map_err(de::Error::custom)?;
        serde_json::from_value(value)
            .map(Self)
            .map_err(de::Error::custom)
    }
}

fn apply_ability_overrides(value: &mut Value) -> Result<(), String> {
    for side in ["attacker", "defender"] {
        let flag = format!("{side}_ability_enabled");
        if let Some(enabled) = value.get(&flag).filter(|flag| !flag.is_null()) {
            let enabled = enabled
                .as_bool()
                .ok_or_else(|| format!("{flag} must be a boolean"))?;
            let set_key = format!("{side}_set");
            let text = value
                .get(&set_key)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("{set_key} must be a string"))?;
            let mut lines = text
                .lines()
                .filter(|line| {
                    !line
                        .trim()
                        .to_ascii_lowercase()
                        .starts_with("ability enabled:")
                })
                .map(str::to_owned)
                .collect::<Vec<_>>();
            lines.push(format!("Ability Enabled: {enabled}"));
            value[set_key] = Value::String(lines.join("\n"));
        }
    }
    for key in ["hits", "benchmarks"] {
        if let Some(entries) = value.get_mut(key).and_then(Value::as_array_mut) {
            for entry in entries {
                apply_ability_overrides(entry)?;
            }
        }
    }
    Ok(())
}

macro_rules! web_calculation_handler {
    ($name:ident, $handler:ident, $request:ty) => {
        async fn $name(
            state: State<AppState>,
            Json(WebCalculation(request)): Json<WebCalculation<$request>>,
        ) -> Result<Json<Value>, WebError> {
            $handler(state, Json(request)).await
        }
    };
}

web_calculation_handler!(web_damage, api_damage, api::DamageRequest);
web_calculation_handler!(web_survive, api_survive, api::HpDefSurvivalRequest);
web_calculation_handler!(
    web_sequence,
    api_sequence,
    api::CombinedHpDefSurvivalRequest
);
web_calculation_handler!(web_ko, api_ko, api::OffensiveKoRequest);
web_calculation_handler!(
    web_optimize_defensive,
    api_optimize_defensive,
    api::OptimizeRequest
);
web_calculation_handler!(
    web_optimize_offensive,
    api_optimize_offensive,
    api::OptimizeRequest
);

async fn api_damage(
    State(state): State<AppState>,
    Json(mut request): Json<api::DamageRequest>,
) -> Result<Json<Value>, WebError> {
    let warnings = warning_messages_from_sets([&request.attacker_set, &request.defender_set]);
    normalize_damage_request(&mut request);
    call_with_data_value(state, ComputeLane::Damage, warnings, move |data| {
        api::calculate_damage_request_with_data(&data, request)
    })
    .await
}

async fn api_survive(
    State(state): State<AppState>,
    Json(mut request): Json<api::HpDefSurvivalRequest>,
) -> Result<Json<Value>, WebError> {
    let warnings = warning_messages_from_sets([&request.attacker_set, &request.defender_set]);
    let optimize_nature = request.optimize_nature;
    let limit = request.limit;
    normalize_survive_request(&mut request);
    let mut response = call_with_data_value(state, ComputeLane::Optimizer, warnings, move |data| {
        api::find_min_hp_def_survival_with_data(&data, request)
    })
    .await?;
    if optimize_nature {
        remove_neutral_nature_results(&mut response.0, limit);
    }
    Ok(response)
}

async fn api_sequence(
    State(state): State<AppState>,
    Json(mut request): Json<api::CombinedHpDefSurvivalRequest>,
) -> Result<Json<Value>, WebError> {
    let warnings = warning_messages_from_sets(
        std::iter::once(&request.defender_set)
            .chain(request.hits.iter().map(|hit| &hit.attacker_set)),
    );
    let optimize_nature = request.optimize_nature;
    let limit = request.limit;
    normalize_sequence_request(&mut request);
    let mut response = call_with_data_value(state, ComputeLane::Optimizer, warnings, move |data| {
        api::find_min_combined_hp_def_survival_with_data(&data, request)
    })
    .await?;
    if optimize_nature {
        remove_neutral_nature_results(&mut response.0, limit);
    }
    Ok(response)
}

async fn api_ko(
    State(state): State<AppState>,
    Json(mut request): Json<api::OffensiveKoRequest>,
) -> Result<Json<Value>, WebError> {
    let warnings = warning_messages_from_sets([&request.attacker_set, &request.defender_set]);
    let optimize_nature = request.optimize_nature;
    let limit = request.limit;
    normalize_ko_request(&mut request);
    let mut response = call_with_data_value(state, ComputeLane::Optimizer, warnings, move |data| {
        api::find_min_offensive_ko_with_data(&data, request)
    })
    .await?;
    if optimize_nature {
        remove_neutral_nature_results(&mut response.0, limit);
    }
    Ok(response)
}

async fn api_optimize_defensive(
    State(state): State<AppState>,
    Json(mut request): Json<api::OptimizeRequest>,
) -> Result<Json<Value>, WebError> {
    let warnings = warning_messages_from_sets(
        request
            .benchmarks
            .iter()
            .flat_map(|benchmark| [&benchmark.attacker_set, &benchmark.defender_set]),
    );
    normalize_optimize_request(&mut request);
    call_with_data_value(state, ComputeLane::Optimizer, warnings, move |data| {
        api::run_defensive_optimization_with_data(&data, request)
    })
    .await
}

async fn api_optimize_offensive(
    State(state): State<AppState>,
    Json(mut request): Json<api::OptimizeRequest>,
) -> Result<Json<Value>, WebError> {
    let warnings = warning_messages_from_sets(
        request
            .benchmarks
            .iter()
            .flat_map(|benchmark| [&benchmark.attacker_set, &benchmark.defender_set]),
    );
    normalize_optimize_request(&mut request);
    call_with_data_value(state, ComputeLane::Optimizer, warnings, move |data| {
        api::run_offensive_optimization_with_data(&data, request)
    })
    .await
}

async fn call_with_data_value<T, F>(
    state: AppState,
    lane: ComputeLane,
    warnings: Vec<String>,
    f: F,
) -> Result<Json<Value>, WebError>
where
    T: Serialize + Send + 'static,
    F: FnOnce(Arc<ChampionsData>) -> Result<T, api::ApiError> + Send + 'static,
{
    let data = state.data.clone();
    let response = run_in_lane(&state.admission, lane, move || f(data)).await??;
    let mut value = serde_json::to_value(response)?;
    attach_warnings(&mut value, warnings);
    Ok(Json(value))
}

/// Reserve a lane slot, then run `f` on the blocking pool.
///
/// Admission happens before the blocking task is spawned so an occupied lane
/// fails fast instead of queuing. The owned permit is moved into the blocking
/// closure, so it is released only when the CPU work actually finishes - including
/// when the HTTP handler has already been dropped by the client.
async fn run_in_lane<T, F>(admission: &Admission, lane: ComputeLane, f: F) -> Result<T, WebError>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let permit = admission.try_acquire(lane)?;
    let result = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        f()
    })
    .await?;
    Ok(result)
}

fn normalize_damage_request(request: &mut api::DamageRequest) {
    request.attacker_set = normalize_showdown_set(&request.attacker_set);
    request.defender_set = normalize_showdown_set(&request.defender_set);
}

fn normalize_survive_request(request: &mut api::HpDefSurvivalRequest) {
    request.attacker_set = normalize_showdown_set(&request.attacker_set);
    request.defender_set = normalize_showdown_set(&request.defender_set);
}

fn normalize_sequence_request(request: &mut api::CombinedHpDefSurvivalRequest) {
    request.defender_set = normalize_showdown_set(&request.defender_set);
    for hit in &mut request.hits {
        hit.attacker_set = normalize_showdown_set(&hit.attacker_set);
    }
}

fn normalize_ko_request(request: &mut api::OffensiveKoRequest) {
    request.attacker_set = normalize_showdown_set(&request.attacker_set);
    request.defender_set = normalize_showdown_set(&request.defender_set);
}

fn normalize_optimize_request(request: &mut api::OptimizeRequest) {
    for benchmark in &mut request.benchmarks {
        benchmark.attacker_set = normalize_showdown_set(&benchmark.attacker_set);
        benchmark.defender_set = normalize_showdown_set(&benchmark.defender_set);
    }
}

fn attach_warnings(value: &mut Value, warnings: Vec<String>) {
    if warnings.is_empty() {
        return;
    }
    let warnings = warnings.into_iter().map(Value::String).collect::<Vec<_>>();
    match value {
        Value::Object(map) => {
            map.insert("warnings".to_owned(), Value::Array(warnings));
        }
        other => {
            *other = json!({
                "matches": other.take(),
                "warnings": warnings
            });
        }
    }
}

fn remove_neutral_nature_results(value: &mut Value, limit: usize) {
    let Some(map) = value.as_object_mut() else {
        return;
    };
    let best = map
        .get_mut("matches")
        .and_then(Value::as_array_mut)
        .map(|matches| {
            matches.retain(|entry| !entry_has_neutral_nature(entry));
            matches.truncate(default_api_limit(limit));
            for (index, entry) in matches.iter_mut().enumerate() {
                if let Some(entry) = entry.as_object_mut() {
                    entry.insert("rank".to_owned(), json!(index + 1));
                }
            }
            matches.first().cloned().unwrap_or(Value::Null)
        });
    if let Some(best) = best {
        map.insert("best".to_owned(), best);
    }
    if map
        .get("closest_miss")
        .is_some_and(entry_has_neutral_nature)
    {
        map.insert("closest_miss".to_owned(), Value::Null);
    }
}

fn entry_has_neutral_nature(entry: &Value) -> bool {
    entry
        .get("nature")
        .and_then(Value::as_str)
        .is_some_and(is_neutral_nature)
}

fn is_neutral_nature(nature: &str) -> bool {
    matches!(
        nature,
        "Hardy" | "Bashful" | "Docile" | "Quirky" | "Serious"
    )
}

fn default_api_limit(limit: usize) -> usize {
    if limit == 0 {
        10
    } else {
        limit
    }
}

fn warning_messages_from_sets<'a>(sets: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut warnings = sets
        .into_iter()
        .filter_map(|set| unsupported_ability(set))
        .map(|ability| {
            format!("Ability {ability} is not supported yet; it was ignored for this calculation.")
        })
        .collect::<Vec<_>>();
    warnings.sort();
    warnings.dedup();
    warnings
}

fn unsupported_ability(text: &str) -> Option<String> {
    let ability = text.lines().find_map(ability_line_value)?;
    spreadlab_rs::data::parse_ability(ability)
        .is_err()
        .then(|| ability.to_owned())
}

fn ability_line_value(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let (label, value) = trimmed.split_once(':')?;
    label
        .eq_ignore_ascii_case("Ability")
        .then(|| value.trim())
        .filter(|value| !value.is_empty())
}

async fn form_damage(State(state): State<AppState>, Form(form): Form<DamageForm>) -> Html<String> {
    render_form_result(ui::Mode::Damage, async {
        let request = form.damage_request()?;
        let response = api_damage(State(state), Json(request)).await?.0;
        serde_json::to_string_pretty(&response).map_err(Into::into)
    })
    .await
}

async fn form_survive(
    State(state): State<AppState>,
    Form(form): Form<SurviveForm>,
) -> Html<String> {
    render_form_result(ui::Mode::Survive, async {
        let request = form.survive_request()?;
        let response = api_survive(State(state), Json(request)).await?.0;
        serde_json::to_string_pretty(&response).map_err(Into::into)
    })
    .await
}

async fn form_sequence(
    State(state): State<AppState>,
    Form(form): Form<SequenceForm>,
) -> Html<String> {
    render_form_result(ui::Mode::Sequence, async {
        let request = form.sequence_request()?;
        let response = api_sequence(State(state), Json(request)).await?.0;
        serde_json::to_string_pretty(&response).map_err(Into::into)
    })
    .await
}

async fn form_ko(State(state): State<AppState>, Form(form): Form<KoForm>) -> Html<String> {
    render_form_result(ui::Mode::Ko, async {
        let request = form.ko_request()?;
        let response = api_ko(State(state), Json(request)).await?.0;
        serde_json::to_string_pretty(&response).map_err(Into::into)
    })
    .await
}

async fn form_optimize(
    State(state): State<AppState>,
    Form(form): Form<OptimizeForm>,
) -> Html<String> {
    render_form_result(ui::Mode::Optimize, async {
        let offensive = form.mode == "offensive";
        let request = form.optimize_request()?;
        let response = if offensive {
            api_optimize_offensive(State(state), Json(request)).await?.0
        } else {
            api_optimize_defensive(State(state), Json(request)).await?.0
        };
        serde_json::to_string_pretty(&response).map_err(Into::into)
    })
    .await
}

async fn render_form_result<F>(mode: ui::Mode, future: F) -> Html<String>
where
    F: std::future::Future<Output = Result<String, WebError>>,
{
    let result = match future.await {
        Ok(json) => ui::ResultBlock::Json(json),
        Err(error) => ui::ResultBlock::Error(error.to_string()),
    };
    Html(ui::render(mode, Some(result)))
}

#[derive(Debug, Deserialize)]
struct DamageForm {
    attacker_set: String,
    defender_set: String,
    move_name: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_u8")]
    move_times_affected: u8,
    #[serde(flatten)]
    field: FieldForm,
}

#[derive(Debug, Deserialize)]
struct SurviveForm {
    #[serde(flatten)]
    damage: DamageForm,
    #[serde(default = "default_max_ko")]
    #[serde(deserialize_with = "de_f32")]
    max_ko_chance: f32,
    #[serde(default = "default_hp_percent")]
    #[serde(deserialize_with = "de_f32")]
    hp_percent: f32,
    #[serde(default)]
    nature: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    optimize_nature: bool,
    #[serde(default = "default_limit")]
    #[serde(deserialize_with = "de_usize")]
    limit: usize,
}

#[derive(Debug, Deserialize)]
struct KoForm {
    #[serde(flatten)]
    damage: DamageForm,
    #[serde(default = "default_min_ko")]
    #[serde(deserialize_with = "de_f32")]
    min_ko_chance: f32,
    #[serde(default)]
    nature: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    optimize_nature: bool,
    #[serde(default = "default_limit")]
    #[serde(deserialize_with = "de_usize")]
    limit: usize,
}

#[derive(Debug, Deserialize)]
struct SequenceForm {
    defender_set: String,
    attacker_set_1: String,
    move_name_1: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_u8")]
    move_times_affected_1: u8,
    attacker_set_2: String,
    move_name_2: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_u8")]
    move_times_affected_2: u8,
    #[serde(default = "default_max_ko")]
    #[serde(deserialize_with = "de_f32")]
    max_ko_chance: f32,
    #[serde(default = "default_hp_percent")]
    #[serde(deserialize_with = "de_f32")]
    hp_percent: f32,
    #[serde(default)]
    nature: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    optimize_nature: bool,
    #[serde(default = "default_limit")]
    #[serde(deserialize_with = "de_usize")]
    limit: usize,
    #[serde(flatten)]
    field: FieldForm,
}

#[derive(Debug, Deserialize)]
struct OptimizeForm {
    mode: String,
    attacker_set: String,
    defender_set: String,
    move_name: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_u8")]
    move_times_affected: u8,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    full_spend: bool,
    #[serde(default = "default_limit")]
    #[serde(deserialize_with = "de_usize")]
    limit: usize,
    #[serde(default)]
    lock_hp: String,
    #[serde(default)]
    lock_attack: String,
    #[serde(default)]
    lock_defense: String,
    #[serde(default)]
    lock_special_attack: String,
    #[serde(default)]
    lock_special_defense: String,
    #[serde(default)]
    lock_speed: String,
    #[serde(flatten)]
    field: FieldForm,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct FieldForm {
    #[serde(default = "default_format")]
    format: String,
    #[serde(default = "default_none")]
    weather: String,
    #[serde(default = "default_none")]
    terrain: String,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    gravity: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    fairy_aura: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    protect: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    helping_hand: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    attacker_tailwind: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    defender_tailwind: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    defender_reflect: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    defender_light_screen: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    defender_aurora_veil: bool,
    #[serde(default)]
    #[serde(deserialize_with = "de_bool")]
    defender_friend_guard: bool,
    #[serde(default = "default_hp_percent")]
    #[serde(deserialize_with = "de_f32")]
    attacker_hp_percent: f32,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    attacker_attack: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    attacker_defense: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    attacker_special_attack: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    attacker_special_defense: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    attacker_speed: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    defender_attack: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    defender_defense: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    defender_special_attack: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    defender_special_defense: i8,
    #[serde(default)]
    #[serde(deserialize_with = "de_i8")]
    defender_speed: i8,
}

impl DamageForm {
    fn damage_request(self) -> Result<api::DamageRequest, WebError> {
        from_value(json!({
            "attacker_set": normalize_showdown_set(&self.attacker_set),
            "defender_set": normalize_showdown_set(&self.defender_set),
            "move_name": self.move_name,
            "move_times_affected": self.move_times_affected,
            "field": self.field.value()
        }))
    }
}

impl SurviveForm {
    fn survive_request(self) -> Result<api::HpDefSurvivalRequest, WebError> {
        from_value(json!({
            "attacker_set": normalize_showdown_set(&self.damage.attacker_set),
            "defender_set": normalize_showdown_set(&self.damage.defender_set),
            "move_name": self.damage.move_name,
            "move_times_affected": self.damage.move_times_affected,
            "field": self.damage.field.value(),
            "max_ko_chance": ko_rolls_to_chance(self.max_ko_chance),
            "hp_percent": self.hp_percent,
            "nature": optional_string(self.nature),
            "optimize_nature": self.optimize_nature,
            "limit": self.limit
        }))
    }
}

impl KoForm {
    fn ko_request(self) -> Result<api::OffensiveKoRequest, WebError> {
        from_value(json!({
            "attacker_set": normalize_showdown_set(&self.damage.attacker_set),
            "defender_set": normalize_showdown_set(&self.damage.defender_set),
            "move_name": self.damage.move_name,
            "move_times_affected": self.damage.move_times_affected,
            "field": self.damage.field.value(),
            "min_ko_chance": ko_rolls_to_chance(self.min_ko_chance),
            "nature": optional_string(self.nature),
            "optimize_nature": self.optimize_nature,
            "limit": self.limit
        }))
    }
}

impl SequenceForm {
    fn sequence_request(self) -> Result<api::CombinedHpDefSurvivalRequest, WebError> {
        let field = self.field.value();
        from_value(json!({
            "defender_set": normalize_showdown_set(&self.defender_set),
            "hits": [
                {
                    "attacker_set": normalize_showdown_set(&self.attacker_set_1),
                    "move_name": self.move_name_1,
                    "move_times_affected": self.move_times_affected_1,
                    "field": field
                },
                {
                    "attacker_set": normalize_showdown_set(&self.attacker_set_2),
                    "move_name": self.move_name_2,
                    "move_times_affected": self.move_times_affected_2,
                    "field": field
                }
            ],
            "max_ko_chance": ko_rolls_to_chance(self.max_ko_chance),
            "hp_percent": self.hp_percent,
            "nature": optional_string(self.nature),
            "optimize_nature": self.optimize_nature,
            "limit": self.limit
        }))
    }
}

impl OptimizeForm {
    fn optimize_request(self) -> Result<api::OptimizeRequest, WebError> {
        from_value(json!({
            "benchmarks": [{
                "attacker_set": normalize_showdown_set(&self.attacker_set),
                "defender_set": normalize_showdown_set(&self.defender_set),
                "move_name": self.move_name,
                "move_times_affected": self.move_times_affected,
                "field": self.field.value()
            }],
            "full_spend": self.full_spend,
            "locked": {
                "hp": optional_u16(self.lock_hp),
                "attack": optional_u16(self.lock_attack),
                "defense": optional_u16(self.lock_defense),
                "special_attack": optional_u16(self.lock_special_attack),
                "special_defense": optional_u16(self.lock_special_defense),
                "speed": optional_u16(self.lock_speed)
            },
            "limit": self.limit
        }))
    }
}

impl FieldForm {
    fn value(self) -> Value {
        json!({
            "format": self.format,
            "weather": self.weather,
            "terrain": self.terrain,
            "gravity": self.gravity,
            "fairy_aura": self.fairy_aura,
            "protect": self.protect,
            "helping_hand": self.helping_hand,
            "attacker_tailwind": self.attacker_tailwind,
            "defender_tailwind": self.defender_tailwind,
            "defender_reflect": self.defender_reflect,
            "defender_light_screen": self.defender_light_screen,
            "defender_aurora_veil": self.defender_aurora_veil,
            "defender_friend_guard": self.defender_friend_guard,
            "attacker_hp_percent": self.attacker_hp_percent,
            "attacker_boosts": {
                "attack": self.attacker_attack,
                "defense": self.attacker_defense,
                "special_attack": self.attacker_special_attack,
                "special_defense": self.attacker_special_defense,
                "speed": self.attacker_speed
            },
            "defender_boosts": {
                "attack": self.defender_attack,
                "defense": self.defender_defense,
                "special_attack": self.defender_special_attack,
                "special_defense": self.defender_special_defense,
                "speed": self.defender_speed
            }
        })
    }
}

fn from_value<T: DeserializeOwned>(value: Value) -> Result<T, WebError> {
    serde_json::from_value(value).map_err(Into::into)
}

fn optional_string(value: String) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn optional_u16(value: String) -> Option<u16> {
    value.trim().parse().ok()
}

fn ko_rolls_to_chance(value: f32) -> f32 {
    if value > 1.0 {
        (value / 16.0).clamp(0.0, 1.0)
    } else {
        value.clamp(0.0, 1.0)
    }
}

fn normalize_showdown_set(text: &str) -> String {
    let mut ev_parts = Vec::new();
    let mut ev_insert_at = None;
    let mut sp_parts = Vec::new();
    let mut sp_insert_at = None;
    let mut is_mega_floette = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.to_ascii_lowercase().starts_with("ability:") {
            if let Some(ability) = ability_line_value(trimmed) {
                if spreadlab_rs::data::parse_ability(ability).is_err() {
                    continue;
                }
            }
        }
        if let Some(payload) = trimmed
            .strip_prefix("EVs:")
            .or_else(|| trimmed.strip_prefix("evs:"))
        {
            if ev_insert_at.is_none() {
                ev_insert_at = Some(out.len());
            }
            ev_parts.extend(
                payload
                    .split('/')
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned),
            );
            continue;
        }
        if let Some(payload) = trimmed
            .strip_prefix("SPs:")
            .or_else(|| trimmed.strip_prefix("sps:"))
        {
            if sp_insert_at.is_none() {
                sp_insert_at = Some(out.len());
            }
            sp_parts.extend(
                payload
                    .split('/')
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned),
            );
            continue;
        }
        let mut line = line.to_owned();
        if trimmed.to_ascii_lowercase().starts_with("floette-mega") {
            is_mega_floette = true;
            line = line.replacen("Floette-Mega", "Mega Floette", 1).replacen(
                "floette-mega",
                "Mega Floette",
                1,
            );
        } else if trimmed.to_ascii_lowercase().starts_with("mega floette") {
            is_mega_floette = true;
        }
        if is_mega_floette && trimmed.eq_ignore_ascii_case("Ability: Flower Veil") {
            line = "Ability: Fairy Aura".to_owned();
        }
        if let Some((name, item)) = line.split_once('@') {
            if spreadlab_rs::data::parse_item(item.trim()).is_err()
                && is_damage_neutral_unsupported_item(item.trim())
            {
                out.push(name.trim_end().to_owned());
            } else {
                out.push(line);
            }
        } else {
            out.push(line);
        }
    }
    let mut insertions = Vec::new();
    if !ev_parts.is_empty() {
        insertions.push((
            ev_insert_at.unwrap_or(1),
            format!("EVs: {}", ev_parts.join(" / ")),
        ));
    }
    if !sp_parts.is_empty() {
        insertions.push((
            sp_insert_at.unwrap_or(1),
            format!("SPs: {}", sp_parts.join(" / ")),
        ));
    }
    insertions.sort_by_key(|(index, _)| *index);
    for (offset, (index, line)) in insertions.into_iter().enumerate() {
        out.insert((index + offset).min(out.len()), line);
    }
    out.join("\n")
}

fn is_damage_neutral_unsupported_item(item: &str) -> bool {
    normalize_item_key(item) == "heavydutyboots"
}

fn normalize_item_key(item: &str) -> String {
    item.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn de_u8<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: Deserializer<'de>,
{
    de_parse(deserializer)
}

fn de_i8<'de, D>(deserializer: D) -> Result<i8, D::Error>
where
    D: Deserializer<'de>,
{
    de_parse(deserializer)
}

fn de_f32<'de, D>(deserializer: D) -> Result<f32, D::Error>
where
    D: Deserializer<'de>,
{
    de_parse(deserializer)
}

fn de_usize<'de, D>(deserializer: D) -> Result<usize, D::Error>
where
    D: Deserializer<'de>,
{
    de_parse(deserializer)
}

fn de_bool<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    Ok(matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "true" | "on" | "1" | "yes"
    ))
}

fn de_parse<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    let value = String::deserialize(deserializer)?;
    value.trim().parse().map_err(de::Error::custom)
}

fn default_format() -> String {
    "Doubles".to_owned()
}

fn default_none() -> String {
    "None".to_owned()
}

fn default_max_ko() -> f32 {
    0.125
}

fn default_min_ko() -> f32 {
    1.0
}

fn default_hp_percent() -> f32 {
    100.0
}

fn default_limit() -> usize {
    10
}

fn showdown_sprite_slug(name: &str) -> String {
    let slug = name
        .trim()
        .to_ascii_lowercase()
        .replace('é', "e")
        .replace(" (hisuian)", "-hisui")
        .replace(" (alolan)", "-alola")
        .replace(" (galarian)", "-galar")
        .replace(" (paldean combat breed)", "-paldea-combat-breed")
        .replace(" (paldean blaze breed)", "-paldea-blaze-breed")
        .replace(" (paldean aqua breed)", "-paldea-aqua-breed")
        .replace(['(', ')', '.', '\'', '’', '♀', '♂', ':'], "")
        .replace(" forme", "")
        .replace(" form", "")
        .replace(' ', "-");

    if let Some(rest) = slug.strip_prefix("mega-") {
        return showdown_prefixed_mega_slug(rest);
    }
    if let Some((species, form)) = slug.split_once("-mega-") {
        return showdown_formed_mega_slug(species, form);
    }
    slug
}

fn showdown_prefixed_mega_slug(rest: &str) -> String {
    let Some((species, form)) = rest.rsplit_once('-') else {
        return format!("{rest}-mega");
    };
    if matches!(form, "x" | "y" | "z") {
        format!("{species}-mega{form}")
    } else if matches!(
        form,
        "m" | "f" | "curly" | "droopy" | "stretchy" | "original"
    ) {
        format!("{species}-{form}mega")
    } else {
        format!("{rest}-mega")
    }
}

fn showdown_formed_mega_slug(species: &str, form: &str) -> String {
    if matches!(form, "x" | "y" | "z") {
        format!("{species}-mega{form}")
    } else {
        format!("{species}-{form}mega")
    }
}

fn sprite_slug(name: &str) -> String {
    name.to_ascii_lowercase()
        .replace('é', "e")
        .replace("mega ", "")
        .replace(" (hisuian)", "-hisui")
        .replace(" (alolan)", "-alola")
        .replace(" (galarian)", "-galar")
        .replace(" (paldean combat breed)", "-paldea-combat-breed")
        .replace(" (paldean blaze breed)", "-paldea-blaze-breed")
        .replace(" (paldean aqua breed)", "-paldea-aqua-breed")
        .replace(['(', ')', '.', '\'', '’', '♀', '♂', ':'], "")
        .replace(" forme", "")
        .replace(" form", "")
        .replace(' ', "-")
}

fn pokeapi_slug(slug: &str) -> String {
    match slug {
        "mega-floette" | "floette-mega" => "floette".to_owned(),
        other => other.to_owned(),
    }
}

fn item_slug(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.eq_ignore_ascii_case("none") || trimmed.is_empty() {
        return "none".to_owned();
    }
    trimmed
        .to_ascii_lowercase()
        .replace('é', "e")
        .replace(['\'', '’', '.'], "")
        .replace(' ', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ability_json_overrides_cover_benchmarks_and_sequence_hits() {
        let mut sequence = json!({
            "defender_set": "Mega Lucario Z\nAbility: Aura Guard\nAbility Enabled: true",
            "defender_ability_enabled": false,
            "hits": [{"attacker_set": "Arcanine\nAbility: Flash Fire", "attacker_ability_enabled": false}]
        });
        apply_ability_overrides(&mut sequence).unwrap();
        assert!(
            !spreadlab_rs::showdown::parse_set(sequence["defender_set"].as_str().unwrap())
                .unwrap()
                .ability_enabled
        );
        assert!(
            !spreadlab_rs::showdown::parse_set(
                sequence["hits"][0]["attacker_set"].as_str().unwrap()
            )
            .unwrap()
            .ability_enabled
        );
        let mut optimization = json!({"benchmarks": [sequence["hits"][0].clone()]});
        apply_ability_overrides(&mut optimization).unwrap();
        assert_eq!(
            optimization["benchmarks"][0]["attacker_set"],
            sequence["hits"][0]["attacker_set"]
        );
        assert_eq!(
            sequence["defender_set"]
                .as_str()
                .unwrap()
                .matches("Ability Enabled:")
                .count(),
            1
        );
    }

    #[test]
    fn ability_json_overrides_validate_types_and_preserve_legacy_clients() {
        let mut legacy = json!({"defender_set": "Arcanine\nAbility Enabled: false"});
        let original = legacy.clone();
        apply_ability_overrides(&mut legacy).unwrap();
        assert_eq!(legacy, original);
        let mut invalid = json!({"defender_set": "Arcanine", "defender_ability_enabled": "false"});
        assert!(apply_ability_overrides(&mut invalid).is_err());
        assert!(apply_ability_overrides(&mut json!({"attacker_ability_enabled": true})).is_err());
    }
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    #[test]
    fn showdown_sprite_slugs_cover_new_and_formed_megas() {
        assert_eq!(showdown_sprite_slug("Mega Eelektross"), "eelektross-mega");
        assert_eq!(showdown_sprite_slug("Floette-Mega"), "floette-mega");
        assert_eq!(showdown_sprite_slug("Mega Raichu X"), "raichu-megax");
        assert_eq!(showdown_sprite_slug("Garchomp-Mega-Z"), "garchomp-megaz");
        assert_eq!(
            showdown_sprite_slug("Tatsugiri-Mega-Curly"),
            "tatsugiri-curlymega"
        );
    }

    #[test]
    fn pokemon_champions_item_catalog_contains_recent_items() {
        let items = pokemon_champions_item_names().collect::<BTreeSet<_>>();

        for item in ["Choice Scarf", "Garchompite", "Barbaracite"] {
            assert!(
                items.contains(item),
                "{item} missing from item selector catalog"
            );
        }
    }

    #[test]
    fn pokemon_champions_item_catalog_has_no_duplicates() {
        let item_count = pokemon_champions_item_names().count();
        let unique_count = pokemon_champions_item_names()
            .collect::<BTreeSet<_>>()
            .len();

        assert_eq!(item_count, unique_count);
    }

    #[test]
    fn champions_item_catalog_is_supported_by_spreadlab_parser() {
        let data = ChampionsData::load().expect("Champions data loads");
        assert_eq!(unsupported_item_names(&data), Vec::<String>::new());
    }

    #[tokio::test]
    async fn regulation_m_c_catalog_reaches_web_endpoints() {
        let data = Arc::new(ChampionsData::load().unwrap());
        let state = AppState::new(data.clone());
        let meta = api_meta(State(state.clone())).await.unwrap().0;
        let types = api_species_types(State(state)).await.0;
        let abilities = api_species_abilities().await.0;
        assert_eq!(
            abilities["Rillaboom"].first().map(String::as_str),
            Some("Grassy Surge")
        );
        assert_eq!(
            abilities["Indeedee-F"].first().map(String::as_str),
            Some("Psychic Surge")
        );
        let additions = [
            "Wigglytuff",
            "Persian",
            "Persian (Alolan)",
            "Farfetch’d",
            "Mr. Mime",
            "Swalot",
            "Salamence",
            "Gogoat",
            "Golisopod",
            "Rillaboom",
            "Cinderace",
            "Inteleon",
            "Thievul",
            "Toxtricity (Amped Form)",
            "Toxtricity (Low Key Form)",
            "Grapploct",
            "Perrserker",
            "Sirfetch’d",
            "Pincurchin",
            "Indeedee (Male)",
            "Indeedee (Female)",
            "Pawmot",
            "Arboliva",
            "Mabosstiff",
            "Baxcalibur",
            "Squawkabilly (Green Plumage)",
            "Squawkabilly (Blue Plumage)",
            "Squawkabilly (Yellow Plumage)",
            "Squawkabilly (White Plumage)",
            "Mega Absol Z",
            "Mega Salamence",
            "Mega Garchomp Z",
            "Mega Lucario Z",
            "Mega Golisopod",
            "Mega Baxcalibur",
        ];
        for name in additions {
            assert!(
                meta.species.iter().any(|entry| entry == name),
                "missing {name}"
            );
            assert!(types.contains_key(name), "missing types for {name}");
            assert!(data.species(name).is_ok(), "cannot parse {name}");
            for ability in &abilities[name] {
                assert!(meta.abilities.contains(ability), "missing {ability}");
                assert!(
                    spreadlab_rs::data::parse_ability(ability).is_ok(),
                    "cannot parse {ability}"
                );
            }
        }
        assert!(meta.regulation.iter().any(|name| name == "Mega Baxcalibur"));
        for item in [
            "Leek",
            "Rocky Helmet",
            "Air Balloon",
            "Red Card",
            "Binding Band",
            "Eject Button",
            "Normal Gem",
            "Terrain Extender",
            "Electric Seed",
            "Psychic Seed",
            "Misty Seed",
            "Grassy Seed",
            "Absolite Z",
            "Salamencite",
            "Garchompite Z",
            "Lucarionite Z",
            "Golisopite",
            "Baxcalibrite",
        ] {
            assert!(
                meta.items.iter().any(|entry| entry == item),
                "missing {item}"
            );
            assert!(
                spreadlab_rs::data::parse_item(item).is_ok(),
                "cannot parse {item}"
            );
        }
        for name in [
            "Boomburst",
            "Overdrive",
            "Drum Beating",
            "Pyro Ball",
            "Snipe Shot",
            "Glaive Rush",
        ] {
            assert!(
                meta.moves.iter().any(|entry| entry == name),
                "missing {name}"
            );
            assert!(data.move_data(name).unwrap().to_damage_move().is_ok());
        }
    }

    #[tokio::test]
    async fn regulation_m_d_catalog_reaches_web_endpoints() {
        let data = Arc::new(ChampionsData::load().unwrap());
        let state = AppState::new(data.clone());
        let meta = api_meta(State(state.clone())).await.unwrap().0;
        let types = api_species_types(State(state)).await.0;
        let abilities = api_species_abilities().await.0;
        assert_eq!(
            abilities["Mega Heatran"].first().map(String::as_str),
            Some("Water Compaction")
        );
        assert_eq!(
            abilities["Mega Tatsugiri"].first().map(String::as_str),
            Some("Special Order")
        );
        assert_eq!(abilities["Regidrago"], vec!["Dragon’s Maw".to_owned()]);
        let additions = [
            "Grumpig",
            "Flygon",
            "Zangoose",
            "Seviper",
            "Kecleon",
            "Regirock",
            "Regice",
            "Registeel",
            "Latias",
            "Latios",
            "Porygon-Z",
            "Heatran",
            "Regigigas",
            "Cryogonal",
            "Cobalion",
            "Terrakion",
            "Virizion",
            "Greninja (Battle Bond)",
            "Regieleki",
            "Regidrago",
            "Grafaiai",
            "Flamigo",
            "Dondozo",
            "Tatsugiri (Curly Form)",
            "Tatsugiri (Droopy Form)",
            "Tatsugiri (Stretchy Form)",
            "Mega Latias",
            "Mega Latios",
            "Mega Heatran",
            "Mega Tatsugiri",
        ];
        for name in additions {
            assert!(
                meta.species.iter().any(|entry| entry == name),
                "missing {name}"
            );
            assert!(
                meta.regulation.iter().any(|entry| entry == name),
                "missing regulation entry {name}"
            );
            assert!(types.contains_key(name), "missing types for {name}");
            assert!(data.species(name).is_ok(), "cannot parse {name}");
            for ability in &abilities[name] {
                assert!(meta.abilities.contains(ability), "missing {ability}");
                assert!(
                    spreadlab_rs::data::parse_ability(ability).is_ok(),
                    "cannot parse {ability}"
                );
            }
        }
        for item in [
            "Choice Band",
            "Toxic Orb",
            "Flame Orb",
            "Choice Specs",
            "Weakness Policy",
            "Assault Vest",
            "Adrenaline Orb",
            "Mirror Herb",
            "Latiasite",
            "Latiosite",
            "Heatranite",
            "Tatsugirinite",
        ] {
            assert!(
                meta.items.iter().any(|entry| entry == item),
                "missing {item}"
            );
            assert!(
                spreadlab_rs::data::parse_item(item).is_ok(),
                "cannot parse {item}"
            );
        }
        for name in [
            "Conversion",
            "Conversion 2",
            "Luster Purge",
            "Mist Ball",
            "Crush Grip",
            "Magma Storm",
            "Thunder Cage",
            "Dragon Energy",
            "Doodle",
        ] {
            assert!(
                meta.moves.iter().any(|entry| entry == name),
                "missing {name}"
            );
            assert!(data.move_data(name).unwrap().to_damage_move().is_ok());
        }
    }

    #[test]
    fn newly_supported_neutral_items_are_preserved_for_core_parse() {
        let normalized = normalize_showdown_set(
            "Kingambit @ Shed Shell\nAbility: Defiant\nAdamant Nature\n- Iron Head",
        );
        assert!(normalized.starts_with("Kingambit @ Shed Shell\n"));
    }

    #[tokio::test]
    async fn aura_guard_reduces_contact_damage_through_web_endpoint() {
        let state = AppState::new(Arc::new(ChampionsData::load().unwrap()));
        for (move_name, contact) in [
            ("Close Combat", true),
            ("Earthquake", false),
            ("Aura Sphere", false),
        ] {
            let mut results = Vec::new();
            for enabled in [false, true] {
                let request = from_value(json!({
                    "attacker_set": "Lucario\nAbility: Inner Focus",
                    "defender_set": format!("Mega Lucario Z @ Lucarionite Z\nAbility: Aura Guard\nAbility Enabled: {enabled}"),
                    "move_name": move_name,
                    "move_times_affected": 0
                })).unwrap();
                results.push(
                    api_damage(State(state.clone()), Json(request))
                        .await
                        .unwrap()
                        .0,
                );
            }
            let baseline = results[0]["rolls"].as_array().unwrap();
            let guarded = results[1]["rolls"].as_array().unwrap();
            for (normal, reduced) in baseline.iter().zip(guarded) {
                let expected = normal.as_u64().unwrap() / if contact { 2 } else { 1 };
                assert_eq!(reduced.as_u64().unwrap(), expected, "{move_name}");
            }
        }
    }

    #[test]
    fn ability_state_is_passed_to_library_without_forcing_activation() {
        let raw = "Arcanine\nAbility: Flash Fire\nAbility Enabled: false";
        assert_eq!(normalize_showdown_set(raw), raw);
        let explicit = format!("{raw}\nAbility On: true");
        assert_eq!(normalize_showdown_set(&explicit), explicit);
    }

    #[test]
    fn battle_relevant_items_are_not_stripped() {
        for item in [
            "Focus Sash",
            "Leftovers",
            "Black Sludge",
            "Safety Goggles",
            "Covert Cloak",
            "Rocky Helmet",
            "Eject Button",
            "Eject Pack",
            "Red Card",
        ] {
            let normalized = normalize_showdown_set(&format!(
                "Kingambit @ {item}\nAbility: Defiant\nAdamant Nature\n- Iron Head"
            ));
            assert!(normalized.contains(item));
        }
    }

    #[test]
    fn unknown_items_still_reach_core_parse_and_fail_loudly() {
        let normalized = normalize_showdown_set(
            "Kingambit @ Definitely Damage Relevant\nAbility: Defiant\nAdamant Nature\n- Iron Head",
        );
        assert!(normalized.contains("@ Definitely Damage Relevant"));
    }

    #[test]
    fn unsupported_abilities_are_warned_and_removed_before_core_parse() {
        let raw = "Garchomp @ Focus Sash\nAbility: Unknown Ability\nJolly Nature\n- Earthquake";
        let normalized = normalize_showdown_set(raw);
        let warnings = warning_messages_from_sets([&raw.to_owned()]);

        assert!(!normalized.contains("Ability: Unknown Ability"));
        assert_eq!(
            warnings,
            vec![
                "Ability Unknown Ability is not supported yet; it was ignored for this calculation."
                    .to_owned()
            ]
        );
    }

    #[test]
    fn optimized_nature_results_drop_neutral_natures() {
        let mut value = json!({
            "best": { "rank": 1, "nature": "Hardy" },
            "matches": [
                { "rank": 1, "nature": "Hardy" },
                { "rank": 2, "nature": "Bold" },
                { "rank": 3, "nature": "Serious" },
                { "rank": 4, "nature": "Calm" }
            ],
            "closest_miss": { "rank": 1, "nature": "Quirky" }
        });

        remove_neutral_nature_results(&mut value, 10);

        assert_eq!(value["best"]["nature"], "Bold");
        assert_eq!(value["matches"][0]["rank"], 1);
        assert_eq!(value["matches"][0]["nature"], "Bold");
        assert_eq!(value["matches"][1]["rank"], 2);
        assert_eq!(value["matches"][1]["nature"], "Calm");
        assert!(value["closest_miss"].is_null());
    }

    #[test]
    fn defensive_optimizer_allows_attacker_sps_over_total_cap() {
        let data = ChampionsData::load().expect("Champions data loads");
        let response = api::find_min_hp_def_survival_with_data(
            &data,
            api::HpDefSurvivalRequest {
                search: None,
                attacker_set: normalize_showdown_set(
                    "Kingambit @ Black Glasses\n\
                     Ability: Defiant\n\
                     SPs: 32 HP / 32 Atk / 32 Def\n\
                     Adamant Nature\n\
                     - Iron Head",
                ),
                defender_set: normalize_showdown_set(
                    "Mega Floette\n\
                     Ability: Fairy Aura\n\
                     Timid Nature\n\
                     - Protect",
                ),
                move_name: "Iron Head".to_owned(),
                max_ko_chance: 0.125,
                hp_percent: Some(100.0),
                nature: None,
                optimize_nature: true,
                limit: 1,
                move_times_affected: 0,
                critical: false,
                field: None,
            },
        )
        .expect("defensive optimization accepts over-cap attacker SP total");

        assert!(response.best.is_some());
    }

    #[tokio::test]
    async fn survive_endpoint_searches_hp_defense_and_special_defense() {
        let state = AppState::new(Arc::new(ChampionsData::load().unwrap()));
        // spreadlab-rs f400166 replaced the HP/Defense plane search with an exact
        // HP/Defense/SpD enumeration, so special damage can now buy SpD instead
        // of only HP. Upstream's audit fixture has a unique fixed-nature minimum
        // of 5 HP / 14 SpD (19 points) at a 0.25 KO ceiling; the retired search
        // returned 26 HP / 0 SpD (26 points).
        let request: api::HpDefSurvivalRequest = from_value(json!({
            "attacker_set": "Dragapult @ Life Orb\nSPs: 32 SpA\nHardy Nature",
            "defender_set": "Mega Salamence\nHardy Nature",
            "move_name": "Dragon Pulse",
            "move_times_affected": 0,
            "max_ko_chance": 0.25,
            "hp_percent": 100.0,
            "optimize_nature": false,
            "limit": 1
        }))
        .unwrap();

        let response = api_survive(State(state), Json(request)).await.unwrap().0;
        let best = &response["best"];
        assert_eq!(best["total_points"], 19);
        assert_eq!(best["sps"]["hp"], 5);
        assert_eq!(best["sps"]["defense"], 0);
        assert_eq!(best["sps"]["special_defense"], 14);
        assert!(best["result"]["ko_chance"].as_f64().unwrap() <= 0.25);
    }

    #[tokio::test]
    async fn survive_endpoint_forwards_library_search_options() {
        let state = AppState::new(Arc::new(ChampionsData::load().unwrap()));
        // The web layer only forwards `search`, so f400166's contract stays
        // authoritative: the parsed Attack/SpA/Speed investment is preserved
        // unless the caller locks it, and an explicit lock reproduces the
        // retired HP/Defense-only minimum. The Floette-Mega default set spends
        // 5 SpA / 22 Spe, which is why the unlocked answer costs 63 SP.
        let request = |search: Value| -> api::HpDefSurvivalRequest {
            let mut body = json!({
                "attacker_set": "Kingambit @ Black Glasses\n\
                                 Ability: Defiant\n\
                                 Adamant Nature\n\
                                 SPs: 32 Atk\n\
                                 - Iron Head",
                "defender_set": "Floette-Mega @ Floettite\n\
                                 Ability: Fairy Aura\n\
                                 Level: 50\n\
                                 EVs: 26 HP / 13 Def / 5 SpA / 22 Spe\n\
                                 Timid Nature\n\
                                 - Dazzling Gleam",
                "move_name": "Iron Head",
                "move_times_affected": 0,
                "max_ko_chance": 0.125,
                "hp_percent": 100.0,
                "nature": "Timid",
                "optimize_nature": false,
                "limit": 1
            });
            body["search"] = search;
            from_value(body).unwrap()
        };

        let preserved = api_survive(State(state.clone()), Json(request(Value::Null)))
            .await
            .unwrap()
            .0;
        let best = &preserved["best"];
        assert_eq!(best["sps"]["hp"], 4);
        assert_eq!(best["sps"]["defense"], 32);
        assert_eq!(best["sps"]["special_attack"], 5);
        assert_eq!(best["sps"]["speed"], 22);
        assert_eq!(best["total_points"], 63);

        let locked = api_survive(
            State(state),
            Json(request(
                json!({ "locked": { "special_attack": 0, "speed": 0 } }),
            )),
        )
        .await
        .unwrap()
        .0;
        let best = &locked["best"];
        assert_eq!(best["sps"]["hp"], 4);
        assert_eq!(best["sps"]["defense"], 32);
        assert_eq!(best["sps"]["special_attack"], 0);
        assert_eq!(best["sps"]["speed"], 0);
        assert_eq!(best["total_points"], 36);
    }

    #[test]
    fn offensive_optimizer_allows_defender_sps_over_total_cap() {
        let data = ChampionsData::load().expect("Champions data loads");
        let response = api::find_min_offensive_ko_with_data(
            &data,
            api::OffensiveKoRequest {
                attacker_set: normalize_showdown_set(
                    "Kingambit @ Black Glasses\n\
                     Ability: Defiant\n\
                     Adamant Nature\n\
                     - Iron Head",
                ),
                defender_set: normalize_showdown_set(
                    "Mega Floette\n\
                     Ability: Fairy Aura\n\
                     SPs: 32 HP / 32 Def / 32 SpD\n\
                     Timid Nature\n\
                     - Protect",
                ),
                move_name: "Iron Head".to_owned(),
                min_ko_chance: 0.0,
                nature: None,
                optimize_nature: true,
                limit: 1,
                move_times_affected: 0,
                critical: false,
                field: None,
            },
        )
        .expect("offensive optimization accepts over-cap defender SP total");

        assert!(response.best.is_some());
    }

    #[test]
    fn busy_web_error_reports_service_unavailable() {
        let response = WebError::Busy("optimizer").into_response();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn admission_rejects_without_running_closure() {
        let admission = Admission::new();
        let held = admission
            .try_acquire(ComputeLane::Damage)
            .expect("first damage slot");
        let ran = Arc::new(AtomicBool::new(false));
        let ran_in_closure = ran.clone();

        let error = run_in_lane(&admission, ComputeLane::Damage, move || {
            ran_in_closure.store(true, Ordering::SeqCst);
        })
        .await
        .expect_err("second damage request must be rejected");

        assert!(matches!(error, WebError::Busy("damage")));
        assert!(
            !ran.load(Ordering::SeqCst),
            "rejected request must not run its blocking closure"
        );
        drop(held);
    }

    #[tokio::test]
    async fn permit_releases_after_success_handler_error_and_panic() {
        let admission = Admission::new();

        assert_eq!(
            run_in_lane(&admission, ComputeLane::Optimizer, || 7)
                .await
                .unwrap(),
            7
        );
        let permit = admission
            .try_acquire(ComputeLane::Optimizer)
            .expect("lane free after success");
        drop(permit);

        let handled: Result<Result<(), &str>, WebError> =
            run_in_lane(&admission, ComputeLane::Damage, || Err("nope")).await;
        assert!(matches!(handled, Ok(Err("nope"))));
        let permit = admission
            .try_acquire(ComputeLane::Damage)
            .expect("lane free after handler error");
        drop(permit);

        let panicked = run_in_lane(&admission, ComputeLane::Optimizer, || -> () {
            panic!("blocking work failed");
        })
        .await;
        assert!(matches!(panicked, Err(WebError::Join(_))));
        let permit = admission
            .try_acquire(ComputeLane::Optimizer)
            .expect("lane free after panic");
        drop(permit);
    }

    #[tokio::test]
    async fn permit_survives_caller_drop_until_work_finishes() {
        let admission = Arc::new(Admission::new());
        let (started_tx, started_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();

        let admission_for_task = admission.clone();
        let handle = tokio::spawn(async move {
            run_in_lane(&admission_for_task, ComputeLane::Optimizer, move || {
                started_tx.send(()).expect("signal start");
                release_rx.recv().expect("wait for release");
            })
            .await
        });

        // Poll instead of blocking: the test runtime is single-threaded, so a
        // blocking recv would starve the spawned task that signals us.
        let started_deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match started_rx.try_recv() {
                Ok(()) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    panic!("blocking job failed to start")
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    assert!(Instant::now() < started_deadline, "blocking job started");
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            }
        }
        // Drop the caller while the blocking CPU work is still running.
        handle.abort();
        let cancelled = handle.await;
        assert!(
            cancelled
                .expect_err("aborted caller future must not resolve")
                .is_cancelled(),
            "caller future must report cancellation"
        );

        assert!(
            admission.try_acquire(ComputeLane::Optimizer).is_err(),
            "permit must stay held inside the detached blocking closure"
        );

        release_tx.send(()).expect("release blocking job");
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Ok(permit) = admission.try_acquire(ComputeLane::Optimizer) {
                drop(permit);
                break;
            }
            assert!(
                Instant::now() < deadline,
                "permit must be released once blocking work finishes"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    #[tokio::test]
    async fn damage_and_optimizer_lanes_are_independent() {
        let admission = Admission::new();
        let optimizer = admission
            .try_acquire(ComputeLane::Optimizer)
            .expect("optimizer slot");

        assert_eq!(
            run_in_lane(&admission, ComputeLane::Damage, || 41)
                .await
                .unwrap(),
            41
        );
        assert!(admission.try_acquire(ComputeLane::Damage).is_ok());
        assert!(admission.try_acquire(ComputeLane::Optimizer).is_err());
        drop(optimizer);
    }

    #[tokio::test]
    async fn compute_endpoints_reject_when_their_lane_is_busy() {
        let state = AppState::new(Arc::new(ChampionsData::load().unwrap()));
        let optimizer = state
            .admission
            .try_acquire(ComputeLane::Optimizer)
            .expect("optimizer slot");
        let damage = state
            .admission
            .try_acquire(ComputeLane::Damage)
            .expect("damage slot");

        let damage_request: api::DamageRequest = from_value(json!({
            "attacker_set": "Lucario\nAbility: Inner Focus",
            "defender_set": "Mega Lucario Z\nAbility: Aura Guard",
            "move_name": "Close Combat",
            "move_times_affected": 0
        }))
        .unwrap();
        let error = api_damage(State(state.clone()), Json(damage_request))
            .await
            .expect_err("damage lane busy");
        assert!(matches!(error, WebError::Busy("damage")));

        let survive_request: api::HpDefSurvivalRequest = from_value(json!({
            "attacker_set": "Kingambit @ Black Glasses\nAbility: Defiant\nAdamant Nature\n- Iron Head",
            "defender_set": "Mega Floette @ Floettite\nAbility: Fairy Aura\nTimid Nature",
            "move_name": "Iron Head",
            "move_times_affected": 0,
            "max_ko_chance": 0.125,
            "hp_percent": 100.0,
            "optimize_nature": false,
            "limit": 1
        }))
        .unwrap();
        let error = api_survive(State(state.clone()), Json(survive_request))
            .await
            .expect_err("optimizer lane busy");
        assert!(matches!(error, WebError::Busy("optimizer")));

        drop(damage);
        drop(optimizer);
    }

    #[test]
    fn sprite_endpoints_reject_traversal_and_unknown_names_while_allowing_catalog() {
        let data = ChampionsData::load().unwrap();

        for bad in ["/tmp/evil", "../etc/passwd", "a/b", "a\\b", ".."] {
            assert!(
                matches!(
                    resolve_pokemon_sprite_target(&data, bad),
                    Err(WebError::InvalidSprite(_))
                ),
                "pokemon sprite must reject path traversal: {bad}"
            );
            assert!(
                matches!(
                    resolve_item_sprite_slug(bad),
                    Err(WebError::InvalidSprite(_))
                ),
                "item sprite must reject path traversal: {bad}"
            );
        }
        assert!(matches!(
            resolve_pokemon_sprite_target(&data, "NotARealPokemon"),
            Err(WebError::NotFound(_))
        ));
        assert!(matches!(
            resolve_item_sprite_slug("NotARealItem"),
            Err(WebError::NotFound(_))
        ));

        assert_eq!(
            resolve_pokemon_sprite_target(&data, "__missingno").unwrap(),
            None
        );
        assert_eq!(resolve_item_sprite_slug("None").unwrap(), None);
        assert_eq!(
            resolve_item_sprite_slug("Energy Root").unwrap().as_deref(),
            Some("energy-root")
        );
        assert_eq!(
            resolve_pokemon_sprite_target(&data, "Floette-Mega")
                .unwrap()
                .map(|(slug, _)| slug)
                .as_deref(),
            Some("floette-mega")
        );

        for species in data.species_names() {
            let (slug, _) = resolve_pokemon_sprite_target(&data, species)
                .unwrap_or_else(|error| panic!("species {species} failed validation: {error}"))
                .unwrap();
            assert!(
                is_valid_sprite_slug(&slug),
                "invalid slug {slug} for {species}"
            );
        }
        for item in pokemon_champions_item_names() {
            let slug = resolve_item_sprite_slug(item)
                .unwrap_or_else(|error| panic!("item {item} failed validation: {error}"))
                .unwrap();
            assert!(
                is_valid_sprite_slug(&slug),
                "invalid slug {slug} for {item}"
            );
        }
    }

    #[tokio::test]
    async fn normalize_preserves_standard_evs_and_floettite_for_acrobatics() {
        let classic = normalize_showdown_set(
            "Kingambit @ Black Glasses\nAbility: Defiant\nEVs: 252 HP / 252 Atk / 4 SpD\nAdamant Nature\n- Iron Head",
        );
        let parsed = spreadlab_rs::showdown::parse_set(&classic).unwrap();
        assert_eq!(parsed.stat_points.hp, 32);
        assert_eq!(parsed.stat_points.attack, 32);
        assert_eq!(parsed.stat_points.special_defense, 1);

        let split = normalize_showdown_set(
            "Kingambit\nAbility: Defiant\nEVs: 60 HP / 196 Atk\nAdamant Nature\n- Iron Head",
        );
        let parsed = spreadlab_rs::showdown::parse_set(&split).unwrap();
        assert_eq!(parsed.stat_points.hp, 8);
        assert_eq!(parsed.stat_points.attack, 25);

        let floette = normalize_showdown_set(
            "Floette-Mega @ Floettite\nAbility: Fairy Aura\nTimid Nature\n- Acrobatics",
        );
        assert!(floette.starts_with("Mega Floette @ Floettite\n"));
        let state = AppState::new(Arc::new(ChampionsData::load().unwrap()));
        let with_stone = api_damage(
            State(state.clone()),
            Json(
                from_value(json!({
                    "attacker_set": "Floette-Mega @ Floettite\nAbility: Fairy Aura\nTimid Nature",
                    "defender_set": "Kingambit\nAbility: Defiant\nAdamant Nature",
                    "move_name": "Acrobatics",
                    "move_times_affected": 0
                }))
                .unwrap(),
            ),
        )
        .await
        .unwrap()
        .0;
        let without_stone = api_damage(
            State(state),
            Json(
                from_value(json!({
                    "attacker_set": "Mega Floette\nAbility: Fairy Aura\nTimid Nature",
                    "defender_set": "Kingambit\nAbility: Defiant\nAdamant Nature",
                    "move_name": "Acrobatics",
                    "move_times_affected": 0
                }))
                .unwrap(),
            ),
        )
        .await
        .unwrap()
        .0;
        assert!(
            with_stone["summary"]["max_damage"].as_u64().unwrap() * 2
                <= without_stone["summary"]["max_damage"].as_u64().unwrap() + 1,
            "holding Floettite must keep Acrobatics at 55 BP instead of 110 BP"
        );
    }

    #[tokio::test]
    async fn attacker_hp_percent_affects_defensive_survival_damage() {
        let state = AppState::new(Arc::new(ChampionsData::load().unwrap()));
        let calc_for_hp = |attacker_hp_percent: f32| {
            let state = state.clone();
            async move {
                let request: api::HpDefSurvivalRequest = from_value(json!({
                    "attacker_set": "Regidrago\nAbility: Dragon’s Maw\nModest Nature\nSPs: 32 SpA\n- Dragon Energy",
                    "defender_set": "Kingambit\nAbility: Defiant\nAdamant Nature",
                    "move_name": "Dragon Energy",
                    "move_times_affected": 0,
                    "max_ko_chance": 0.125,
                    "hp_percent": 100.0,
                    "optimize_nature": false,
                    "limit": 1,
                    "field": {
                        "format": "Doubles",
                        "attacker_hp_percent": attacker_hp_percent
                    }
                }))
                .unwrap();
                api_survive(State(state), Json(request)).await.unwrap().0
            }
        };

        let full = calc_for_hp(100.0).await;
        let half = calc_for_hp(50.0).await;
        let full_max = full["best"]["result"]["max_damage"].as_u64().unwrap();
        let half_max = half["best"]["result"]["max_damage"].as_u64().unwrap();
        assert!(
            half_max < full_max,
            "50% attacker HP should reduce Dragon Energy damage ({half_max} vs {full_max})"
        );
    }
}
