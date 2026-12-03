use leptos::prelude::*;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Damage,
    Survive,
    Sequence,
    Ko,
    Optimize,
}

pub enum ResultBlock {
    Json(String),
    Error(String),
}

pub fn render(mode: Mode, result: Option<ResultBlock>) -> String {
    let middle = format!(
        r#"<div class="middle-workspace">{field}<section class="calc-panel" aria-label="Spread optimization">{calc}</section></div>"#,
        field = field_panel(),
        calc = calculation_panel(mode),
    );
    let (hero, rankings) = split_results(mode, result.as_ref());
    let body = format!(
        r##"{top}
{dialog}
<form method="post" action="{action}" class="workspace">
  {hidden_sets}
  <section id="results" class="results-panel results-hero" aria-label="Calculation results" aria-live="polite" aria-busy="false" tabindex="-1">{hero}</section>
  {sets}
  <section class="rankings-panel" data-rankings-panel aria-label="Ranked spreads"{rankings_hidden}>{rankings}</section>
  <a class="mobile-result-link" href="#results">View results <span data-mobile-result>Ready</span></a>
</form>
<footer class="app-footer"><a class="version-link" href="https://github.com/D35P4C1T0/SpreadLab-web" target="_blank" rel="noopener noreferrer">SpreadLab v{version}</a> · Pokémon Champions · Regulation M-D</footer>
{early_restore}"##,
        top = topbar(mode),
        dialog = shell_dialog(),
        action = mode.action(),
        hidden_sets = hidden_sets(mode),
        hero = hero,
        sets = pokemon_sets(mode, &middle),
        rankings = rankings,
        rankings_hidden = if rankings.is_empty() { " hidden" } else { "" },
        version = env!("CARGO_PKG_VERSION"),
        early_restore = early_restore_script(),
    );
    render_shell(mode.title(), body)
}

fn early_restore_script() -> &'static str {
    r#"<script>
(() => {
  const key = "spreadlab.webui.state.v1";
  const escapeHtml = (value) => String(value ?? "").replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[ch]));
  const setValue = (selector, value) => {
    if (value == null || value === "") return;
    const input = document.querySelector(selector);
    if (input) input.value = value;
  };
  const setChecked = (selector, checked) => {
    const input = document.querySelector(selector);
    if (input && typeof checked === "boolean") input.checked = checked;
  };
  const setSelectedMove = (moveName) => {
    if (!moveName) return;
    setValue('[name="move_name"]', moveName);
    document.querySelectorAll(".move").forEach((node) => {
      node.classList.toggle("selected", node.dataset.move === moveName);
    });
  };
  const firstLine = (lines, matcher, fallback = "") => {
    const line = lines.find((entry) => matcher.test(entry));
    return line ? line.replace(matcher, "").trim() : fallback;
  };
  const parseSet = (text) => {
    const lines = String(text || "").split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
    const [rawName = "Unknown", rawItem = "None"] = (lines[0] || "Unknown").split("@").map((part) => part.trim());
    return {
      name: rawName || "Unknown",
      item: rawItem || "None",
      ability: firstLine(lines, /^Ability:\s*/i, "None"),
    };
  };
  const typeClass = (type) => `type-badge type-${String(type).toLowerCase().replace(/[^a-z0-9]+/g, "-")}`;
  const renderCard = (key, text) => {
    const card = document.querySelector(`[data-set-card="${key}"]`);
    if (!card || !text) return;
    const parsed = parseSet(text);
    const name = card.querySelector('[data-field="name"]');
    if (name) name.textContent = parsed.name;
    card.querySelector('[data-field="ability"]')?.replaceChildren(document.createTextNode(parsed.ability));
    card.querySelector('[data-field="item"]')?.replaceChildren(document.createTextNode(parsed.item));
    const types = card.querySelector('[data-field="types"]');
    const savedTypes = key === "attacker" ? window.__spreadlabEarlyState?.attackerTypes : window.__spreadlabEarlyState?.defenderTypes;
    if (types && Array.isArray(savedTypes) && savedTypes.length) {
      types.innerHTML = savedTypes.map((type) => `<span class="pokemon-type-icon" data-type="${escapeHtml(type)}" title="${escapeHtml(type)}" aria-label="${escapeHtml(type)} type"><img src="/assets/type-icons/${String(type).toLowerCase()}.svg" alt="" aria-hidden="true"/><span class="sr-only">${escapeHtml(type)}</span></span>`).join("");
    } else if (types) {
      types.innerHTML = '<span class="type type-unknown">...</span>';
    }
    const sprite = card.querySelector("[data-sprite-name]");
    if (sprite) {
      sprite.dataset.spriteName = parsed.name;
      sprite.src = `/api/sprite/${encodeURIComponent(parsed.name)}?v=static-1`;
      sprite.alt = `${parsed.name} sprite`;
    }
    const item = card.querySelector("[data-item-sprite]");
    if (item) {
      item.dataset.itemSprite = parsed.item;
      item.src = `/api/item-sprite/${encodeURIComponent(parsed.item)}`;
      item.alt = parsed.item;
    }
  };
  try {
    const state = JSON.parse(localStorage.getItem(key) || "null");
    if (!state) return;
    window.__spreadlabEarlyState = state;
const cleanSet = (text) => typeof text === "string" ? text.replace(/^\s*Ability Enabled:.*(?:\r?\n|$)/gim, "") : text;
setValue('[data-set-card="attacker"] .raw-editor', cleanSet(state.attacker));
setValue('[data-set-card="defender"] .raw-editor', cleanSet(state.defender));
setSelectedMove(state.move);
setValue('[name="move_times_affected"]', state.moveTimesAffected);
setValue('[name="attacker_hp_percent"]', state.attackerHpPercent);
setValue('[name="hp_percent"]', state.hpPercent);
    setValue('[name="max_ko_chance"]', state.maxKo);
    setValue('[name="min_ko_chance"]', state.minKo);
    setValue('[name="hit_goal"]', state.hitGoal);
    setValue('[name="limit"]', state.limit);
    setValue('[data-set-card="attacker"] [data-card-nature]', state.attackerNature);
    setValue('[data-set-card="defender"] [data-card-nature]', state.defenderNature);
    setChecked('[data-set-card="attacker"] [data-ability-toggle]', state.attackerAbilityOn);
    setChecked('[data-set-card="defender"] [data-ability-toggle]', state.defenderAbilityOn);
    setValue('[data-set-card="attacker"] [data-status-select]', state.attackerStatus);
    setValue('[data-set-card="defender"] [data-status-select]', state.defenderStatus);
    for (const [name, value] of Object.entries(state.boosts || {})) setValue(`[name="${CSS.escape(name)}"]`, value);
    for (const [move, checked] of Object.entries(state.crits || {})) setChecked(`[data-crit-move="${CSS.escape(move)}"]`, checked);
    renderCard("attacker", state.attacker);
    renderCard("defender", state.defender);
  } catch (_) {}
})();
</script>"#
}

fn render_shell(title: &str, body: String) -> String {
    let title = title.to_owned();
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{format!("SpreadLab - {title}")}</title>
                <link rel="icon" href="/api/item-sprite/Energy%20Root"/>
        <script>{r#"try{const t=localStorage.getItem("spreadlab.theme");if(t)document.documentElement.dataset.theme=t;}catch(_){}"#}</script>
        <link rel="stylesheet" href="/assets/app.css?v=20261204-3"/>
        <link rel="preload" href="/api/pokemon-list" r#as="fetch" crossorigin="anonymous"/>
        <link rel="preload" href="/api/species-abilities" r#as="fetch" crossorigin="anonymous"/>
        <link rel="preload" href="/api/species-types" r#as="fetch" crossorigin="anonymous"/>
        <link rel="preload" href="/api/move-types" r#as="fetch" crossorigin="anonymous"/>
        <script defer src="/assets/setdex_ncp-g10.js?v=3c31b622"></script>
        <script defer src="/assets/common-sets.js?v=202608-mb"></script>
        <script defer src="/assets/app.js?v=20261204-3"></script>
            </head>
            <body inner_html=body></body>
        </html>
    }
    .to_html()
}

fn topbar(mode: Mode) -> String {
    let defensive = if mode != Mode::Ko { "active" } else { "" };
    let offensive = if mode == Mode::Ko { "active" } else { "" };
    format!(
        r#"<header class="app-top">
  <div class="brand">
    <div class="brand-mark"><img src="/api/item-sprite/Energy%20Root" alt="SpreadLab"/></div>
    <strong>SpreadLab</strong>
    <span>Reg M-D</span>
  </div>
  <nav class="mode-tabs" aria-label="Calculator mode">
    <a class="{defensive}" href="/survive">Defensive</a>
    <a class="{offensive}" href="/ko">Offensive</a>
  </nav>
  <div class="topbar-actions">
    <nav class="utility-nav" aria-label="Tools">
      <button type="button" data-open-dialog="saved">Saved Sets</button>
      <button type="button" data-open-dialog="metagame">Metagame</button>
      <button type="button" data-open-dialog="guides">Guides</button>
    </nav>
    <button type="button" class="theme-toggle" data-toggle-theme aria-label="Toggle light or dark theme" title="Toggle light / dark theme"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg></button>
    <button type="button" class="settings-action" data-open-dialog="settings" aria-label="Display settings" title="Settings"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/></svg></button>
  </div>
</header>"#
    )
}

fn shell_dialog() -> &'static str {
    r##"<dialog id="shell-dialog" aria-labelledby="shell-dialog-title">
  <div class="dialog-heading"><h2 id="shell-dialog-title"></h2><button type="button" data-close-dialog aria-label="Close dialog"><svg viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="m6 6 12 12M18 6 6 18"/></svg></button></div>
  <div data-dialog-content></div>
</dialog>"##
}

fn calculation_panel(mode: Mode) -> String {
    let hit_goal = if mode == Mode::Ko {
        ""
    } else {
        r#"<label class="hit-goal">KO target<select name="hit_goal"><option value="1" selected>OHKO</option><option value="2">2HKO</option><option value="3">3HKO</option></select></label>"#
    };
    format!(
        r#"<div class="section-title"><span class="step-index">1</span><div><b>Optimization</b><small>Find the optimal spread · updates automatically</small></div></div>
<input name="move_name" type="hidden" value="Iron Head"/>
{hit_goal}
{effect_controls}
{chance_controls}
<button class="primary" type="submit">Recalculate</button>"#,
        hit_goal = hit_goal,
        effect_controls = effect_controls(mode),
        chance_controls = chance_controls(mode),
    )
}

fn pokemon_sets(mode: Mode, middle: &str) -> String {
    let defender_label = "Defender";
    format!(
        r#"<div class="matchup-grid">
    <article class="poke-card {attacker_optimized}" data-set-card="attacker">
      <div class="card-head"><div><b class="side-kicker"><span class="side-icon" aria-hidden="true">⚔</span> Attacker</b></div><button class="raw-toggle" type="button" aria-expanded="false">Paste / edit set</button></div>

      <div class="poke-row">
        <div class="sprite"><img data-sprite-name="Kingambit" src="/api/sprite/Kingambit?v=static-1" alt="Kingambit sprite"/><img class="held-item-sprite" data-item-sprite="Black Glasses" src="/api/item-sprite/Black%20Glasses" alt="Black Glasses"/></div>
        <div>
          <div class="slot pokemon-slot"><div class="pokemon-combobox select2-container" data-pokemon-combobox="attacker"><button class="select2-choice pokemon-choice" type="button" aria-expanded="false" aria-label="Attacker Pokemon"><span class="select2-chosen" data-pokemon-choice="attacker">Kingambit</span><span class="select2-arrow"><b></b></span></button><div class="pokemon-menu select2-drop" data-pokemon-menu="attacker"><div class="select2-search"><input class="pokemon-selector" data-pokemon-selector="attacker" value="Kingambit" autocomplete="off" role="combobox" aria-label="Search Attacker Pokemon"/></div><div class="pokemon-options" data-pokemon-options="attacker" role="listbox"></div></div></div><label class="form-selector" data-form-control hidden>Form<select data-form-selector="attacker" aria-label="Attacker form"></select></label></div>
          <h2 class="sr-only" data-field="name">Kingambit</h2>
          <div data-field="types"><span class="pokemon-type-icon" title="Dark" aria-label="Dark type"><img src="/assets/type-icons/dark.svg" alt="" aria-hidden="true"/><span class="sr-only">Dark</span></span><span class="pokemon-type-icon" title="Steel" aria-label="Steel type"><img src="/assets/type-icons/steel.svg" alt="" aria-hidden="true"/><span class="sr-only">Steel</span></span></div>
        </div>
      </div>

      <textarea class="raw-editor" aria-label="Attacker Showdown set" data-hidden-target="attacker_set">{attacker}</textarea>

      <div class="moves-section">
        <div class="moves" data-field="moves">
          <div class="move selected" data-move="Iron Head"><button class="move-select" type="button">Iron Head <span>Steel</span></button><label class="crit-toggle"><input type="checkbox" data-crit-move="Iron Head"/>Crit</label><button class="move-delete" type="button" data-delete-move="Iron Head" aria-label="Delete Iron Head">&#128465;&#xfe0e;</button></div>
          <div class="move" data-move="Knock Off"><button class="move-select" type="button">Knock Off <span>Dark</span></button><label class="crit-toggle"><input type="checkbox" data-crit-move="Knock Off"/>Crit</label><button class="move-delete" type="button" data-delete-move="Knock Off" aria-label="Delete Knock Off">&#128465;&#xfe0e;</button></div>
          <div class="move" data-move="Sucker Punch"><button class="move-select" type="button">Sucker Punch <span>Dark</span></button><label class="crit-toggle"><input type="checkbox" data-crit-move="Sucker Punch"/>Crit</label><button class="move-delete" type="button" data-delete-move="Sucker Punch" aria-label="Delete Sucker Punch">&#128465;&#xfe0e;</button></div>
          <div class="move" data-move="Swords Dance"><button class="move-select" type="button">Swords Dance <span>Normal</span></button><label class="crit-toggle"><input type="checkbox" data-crit-move="Swords Dance"/>Crit</label><button class="move-delete" type="button" data-delete-move="Swords Dance" aria-label="Delete Swords Dance">&#128465;&#xfe0e;</button></div>
        </div>
        <div class="move-picker"><select data-move-selector aria-label="Add a move"><option value="">+ Add move…</option></select></div>
      </div>
      {attacker_hp_row}
      <div class="loadout"><div class="ability-control"><label>Ability<span data-field="ability" class="sr-only">Defiant</span><select data-ability-select="attacker" aria-label="attacker ability"><option>Defiant</option></select></label><label class="ability-toggle"><input type="checkbox" data-ability-toggle="attacker" aria-label="attacker ability active" checked/>Active</label></div><div class="item-control"><small>Item</small><p class="item-line"><span class="item-label">Item:</span><span data-field="item" class="sr-only">Black Glasses</span><span class="pokemon-combobox item-combobox select2-container" data-item-combobox="attacker"><button class="select2-choice item-choice" type="button" aria-expanded="false" aria-label="Attacker Item"><span class="select2-chosen" data-item-choice="attacker">Black Glasses</span><span class="select2-arrow"><b></b></span></button><span class="pokemon-menu select2-drop" data-item-menu="attacker"><span class="select2-search"><input class="pokemon-selector item-selector" data-item-selector="attacker" value="Black Glasses" autocomplete="off" role="combobox" aria-label="Search Attacker Item"/></span><span class="pokemon-options" data-item-options="attacker" role="listbox"></span></span></span></p></div><label class="status">Status {status_attacker}</label></div>
      {attacker_stats}
      <footer class="card-footer">{set_library}</footer>
    </article>
    {middle}
    <article class="poke-card {defender_optimized}" data-set-card="defender">
      <div class="card-head"><div><b class="side-kicker"><svg class="side-icon" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 3 4 6v6c0 5 8 9 8 9s8-4 8-9V6Z"/></svg> {defender_label}</b></div><button class="raw-toggle" type="button" aria-expanded="false">Paste / edit set</button></div>

      <div class="poke-row">
        <div class="sprite"><img data-sprite-name="Floette-Mega" src="/api/sprite/Floette-Mega?v=static-1" alt="Floette-Mega sprite"/><img class="held-item-sprite" data-item-sprite="Floettite" src="/api/item-sprite/Floettite" alt="Floettite"/></div>
        <div>
          <div class="slot defender-slot"><div class="pokemon-combobox select2-container" data-pokemon-combobox="defender"><button class="select2-choice pokemon-choice" type="button" aria-expanded="false" aria-label="Defender Pokemon"><span class="select2-chosen" data-pokemon-choice="defender">Floette</span><span class="select2-arrow"><b></b></span></button><div class="pokemon-menu select2-drop" data-pokemon-menu="defender"><div class="select2-search"><input class="pokemon-selector" data-pokemon-selector="defender" value="Floette" autocomplete="off" role="combobox" aria-label="Search Defender Pokemon"/></div><div class="pokemon-options" data-pokemon-options="defender" role="listbox"></div></div></div><label class="form-selector" data-form-control hidden>Form<select data-form-selector="defender" aria-label="Defender form"></select></label></div>
          <h2 class="sr-only" data-field="name">Floette-Mega</h2>
          <div data-field="types"><span class="pokemon-type-icon" title="Fairy" aria-label="Fairy type"><img src="/assets/type-icons/fairy.svg" alt="" aria-hidden="true"/><span class="sr-only">Fairy</span></span></div>
        </div>
      </div>

      <textarea class="raw-editor" aria-label="Defender Showdown set" data-hidden-target="defender_set">{defender}</textarea>

      <div class="defender-hp-row"><label>Current HP %<input name="hp_percent" type="number" min="1" max="100" value="100"/></label><span class="defender-hp-hint">Starting HP before damage</span></div>

      <div class="loadout"><div class="ability-control"><label>Ability<span data-field="ability" class="sr-only">Fairy Aura</span><select data-ability-select="defender" aria-label="defender ability"><option>Fairy Aura</option></select></label><label class="ability-toggle"><input type="checkbox" data-ability-toggle="defender" aria-label="defender ability active" checked/>Active</label></div><div class="item-control"><small>Item</small><p class="item-line"><span class="item-label">Item:</span><span data-field="item" class="sr-only">Floettite</span><span class="pokemon-combobox item-combobox select2-container" data-item-combobox="defender"><button class="select2-choice item-choice" type="button" aria-expanded="false" aria-label="Defender Item"><span class="select2-chosen" data-item-choice="defender">Floettite</span><span class="select2-arrow"><b></b></span></button><span class="pokemon-menu select2-drop" data-item-menu="defender"><span class="select2-search"><input class="pokemon-selector item-selector" data-item-selector="defender" value="Floettite" autocomplete="off" role="combobox" aria-label="Search Defender Item"/></span><span class="pokemon-options" data-item-options="defender" role="listbox"></span></span></span></p></div><label class="status">Status {status_defender}</label></div>
      {defender_stats}
      <footer class="card-footer">{set_library}</footer>
    </article>
  </div>"#,
        attacker = sample_attacker(),
        defender = sample_defender(),
        status_attacker = status_select("attacker", Some("Healthy")),
        status_defender = status_select("defender", Some("Healthy")),
        attacker_optimized = if mode == Mode::Ko {
            "optimized-card"
        } else {
            ""
        },
        defender_optimized = if mode == Mode::Ko {
            ""
        } else {
            "optimized-card"
        },
        attacker_hp_row = if mode == Mode::Ko {
            ""
        } else {
            r#"<div class="defender-hp-row"><label>Current HP %<input name="attacker_hp_percent" type="number" min="1" max="100" value="100"/></label><span class="defender-hp-hint">For Eruption, Dragon Energy, Blaze…</span></div>"#
        },
        attacker_stats = stat_table(
            "attacker",
            &nature_select("card-nature", Some("Adamant")),
            mode == Mode::Ko,
            false,
            [0, 32, 0, 0, 0, 0],
            false,
        ),
        defender_stats = stat_table(
            "defender",
            &nature_select("card-nature defender-card-nature", Some("Timid")),
            mode != Mode::Ko,
            true,
            [4, 0, 0, 0, 28, 0],
            true,
        ),
        set_library = set_library_controls(),
    )
}

fn set_library_controls() -> &'static str {
    r#"<div class="set-library">
  <button type="button" data-save-set>Save set</button>
  <button type="button" data-delete-set disabled>Delete</button>
  <div class="save-set-row" data-save-set-row hidden>
    <input type="text" data-save-set-name maxlength="48" placeholder="Set name" aria-label="Saved set name"/>
    <button type="button" data-confirm-save>Save</button>
    <button type="button" data-cancel-save>Cancel</button>
  </div>
</div>"#
}

fn field_panel() -> &'static str {
    r#"<section class="panel field" aria-label="Battle conditions">
  <div class="section-title field-head"><b>Field</b><button class="swap-action" type="button" aria-label="Swap attacker and defender" title="Swap attacker and defender"><span>⇄</span> Swap</button></div>
  <div class="field-group"><span class="field-label" id="format-label">Format</span><div class="choice-row format" role="group" aria-labelledby="format-label" data-toggle-group>
    <label><input type="radio" name="format" value="Singles"/>Singles</label>
    <label><input type="radio" name="format" value="Doubles" checked/>Doubles</label>
  </div></div>
  <div class="field-group"><span class="field-label" id="weather-label">Weather</span><div class="choice-row five" role="group" aria-labelledby="weather-label" data-toggle-group>
    <label><input type="radio" name="weather" value="None" checked/>None</label>
    <label><input type="radio" name="weather" value="Sun"/>Sun</label>
    <label><input type="radio" name="weather" value="Rain"/>Rain</label>
    <label><input type="radio" name="weather" value="Sand"/>Sand</label>
    <label><input type="radio" name="weather" value="Snow"/>Snow</label>
  </div></div>
  <div class="field-group"><span class="field-label" id="terrain-label">Terrain</span><div class="choice-row five" role="group" aria-labelledby="terrain-label" data-toggle-group>
    <label><input type="radio" name="terrain" value="None" checked/>None</label>
    <label><input type="radio" name="terrain" value="Electric"/>Elec</label>
    <label><input type="radio" name="terrain" value="Grassy"/>Grass</label>
    <label><input type="radio" name="terrain" value="Misty"/>Misty</label>
    <label><input type="radio" name="terrain" value="Psychic"/>Psych</label>
  </div></div>
  <div class="field-group effects-group"><span class="field-label" id="effects-label">Effects</span><div class="conditions" role="group" aria-labelledby="effects-label" data-toggle-group>
    <label><input name="fairy_aura" type="checkbox" value="true"/>Fairy Aura</label>
    <label><input name="gravity" type="checkbox" value="true"/>Gravity</label>
    <label><input name="protect" type="checkbox" value="true"/>Protect</label>
    <label><input name="helping_hand" type="checkbox" value="true"/>Helping Hand</label>
    <label><input name="defender_aurora_veil" type="checkbox" value="true"/>Aurora Veil</label>
    <label><input name="defender_reflect" type="checkbox" value="true"/>Reflect</label>
    <label><input name="defender_light_screen" type="checkbox" value="true"/>Light Screen</label>
    <label><input name="defender_friend_guard" type="checkbox" value="true"/>Friend Guard</label>
  </div></div>
</section>"#
}

fn split_results(mode: Mode, result: Option<&ResultBlock>) -> (String, String) {
    match result {
        Some(ResultBlock::Error(error)) => (
            result_shell(
                &format!(
                    r#"<article class="best-card error-card"><h2>Run failed</h2><p>{}</p></article>"#,
                    escape(error)
                ),
                "",
            ),
            String::new(),
        ),
        Some(ResultBlock::Json(json)) => split_json_result(mode, json),
        None => (
            result_shell(
                r#"<article class="best-card empty-state"><h2>Live results</h2><p>Select a move to calculate.</p></article>"#,
                "",
            ),
            String::new(),
        ),
    }
}

fn split_json_result(mode: Mode, json: &str) -> (String, String) {
    let value = match serde_json::from_str::<Value>(json) {
        Ok(value) => value,
        Err(_) => {
            return (
                result_shell(
                    &format!(r#"<pre class="json-result visible">{}</pre>"#, escape(json)),
                    "",
                ),
                String::new(),
            )
        }
    };
    if let Some(summary) = value.get("summary") {
        return (
            result_shell(&damage_card(summary, value.get("rolls")), ""),
            String::new(),
        );
    }

    let matches = if value.is_array() {
        value.as_array().cloned().unwrap_or_default()
    } else {
        value
            .get("matches")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let best = value
        .get("best")
        .cloned()
        .or_else(|| matches.first().cloned())
        .unwrap_or(Value::Null);
    if best.is_null() {
        return (
            result_shell(
                r#"<article class="best-card empty-state"><h2>No matching spread</h2><p>No spread meets this target. Adjust the KO chance, nature, or battle conditions.</p></article>"#,
                "",
            ),
            String::new(),
        );
    }
    let mut hero = String::new();
    if let Some(result) = best.get("result").or_else(|| best.get("combined")) {
        hero.push_str(&damage_card(
            result,
            best.get("rolls").or_else(|| result.get("rolls")),
        ));
    }
    hero.push_str(&best_spread_card(&best, mode));
    let rankings = if matches.is_empty() {
        String::new()
    } else {
        matches_table(&matches)
    };
    (result_shell(&hero, ""), rankings)
}

#[cfg(test)]
fn render_json_result(mode: Mode, json: &str) -> String {
    let (hero, rankings) = split_json_result(mode, json);
    format!("{hero}{rankings}")
}

fn result_shell(body: &str, extra: &str) -> String {
    format!(
        r#"<div class="results-head"><b>Results</b></div>
{body}{extra}
<div class="result-actions"><button type="button" disabled aria-disabled="true">▣ Copy Set</button><button type="button" disabled aria-disabled="true">⇩ Download JSON</button><button class="share-action" type="button" disabled aria-disabled="true">↗ Share Link</button></div>"#
    )
}

fn best_spread_card(best: &Value, _mode: Mode) -> String {
    let nature = best.get("nature").and_then(Value::as_str).unwrap_or("Any");
    let sp_line = best
        .get("sp_line")
        .and_then(Value::as_str)
        .unwrap_or("No match")
        .trim_start_matches("SPs:")
        .trim();
    let total = best
        .get("total_points")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let stats = best.get("final_stats").unwrap_or(&Value::Null);
    format!(
        r#"<article class="best-card" data-tab-panel="best" aria-label="Optimized spread">
  <div class="spread-summary"><b>{nature}</b><span>{sp_line}</span><small>{total} / 66 SP used</small></div>
  <div class="target-stats">{target_hp}{stats}</div>
</article>"#,
        target_hp = if _mode == Mode::Ko {
            String::new()
        } else {
            format!(
                r#"<p class="target-hp">Target HP: <b>{}</b></p>"#,
                num(stats, "hp")
            )
        },
        stats = final_stats(stats),
    )
}

fn damage_card(summary: &Value, rolls: Option<&Value>) -> String {
    let min = num(summary, "min_damage");
    let max = num(summary, "max_damage");
    let pmin = summary
        .get("percent_min")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let pmax = summary
        .get("percent_max")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let ko_raw = summary.get("ko_chance").and_then(Value::as_f64);
    let ko = ko_raw.map(percent).unwrap_or_else(|| "-".to_owned());
    let tone = if pmax >= 85.0 || ko_raw.is_some_and(|value| value >= 0.5) {
        "is-lethal"
    } else if pmax >= 50.0 || ko_raw.is_some_and(|value| value > 0.0) {
        "is-warn"
    } else {
        "is-safe"
    };
    let pmin_clamped = pmin.clamp(0.0, 100.0);
    let pmax_clamped = pmax.clamp(0.0, 100.0);
    format!(
        r#"<article class="damage-card" data-tab-panel="damage">
  <div class="damage-grid">
    <div><small>Damage</small><b>{min}–{max} <span class="unit">HP</span></b><span>{pmin:.1}–{pmax:.1}%</span></div>
    <div><small>KO Chance</small><b class="ko-metric {tone}">{ko}</b></div>
    <div><small>Max damage</small><b>{max} HP</b></div>
  </div>
  <div class="meter {tone}"><span style="width: {pmax_clamped}%"></span><span class="damage-range" style="left: {pmin_clamped}%; width: {range}%"></span></div>
  {rolls}
</article>"#,
        range = (pmax_clamped - pmin_clamped).max(0.0),
        rolls = damage_rolls(rolls),
    )
}

fn damage_rolls(rolls: Option<&Value>) -> String {
    let Some(rolls) = rolls.and_then(Value::as_array) else {
        return String::new();
    };
    let values = rolls
        .iter()
        .map(|roll| escape(&roll.to_string()))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        r#"<details class="damage-rolls"><summary>{} damage rolls</summary><code>{}</code></details>"#,
        rolls.len(),
        values
    )
}

fn matches_table(matches: &[Value]) -> String {
    let rows = matches
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let row_class = if index == 0 { "best-row" } else { "" };
            let rank = num(entry, "rank");
            let nature = entry.get("nature").and_then(Value::as_str).unwrap_or("-");
            let sp_line = entry.get("sp_line").and_then(Value::as_str).unwrap_or("-");
            let result = entry.get("result").or_else(|| entry.get("combined")).unwrap_or(&Value::Null);
            let ko = result
                .get("ko_chance")
                .and_then(Value::as_f64)
                .map(percent)
                .unwrap_or_else(|| "-".to_owned());
            format!(
                "<tr class=\"{row_class}\"><td>{rank}</td><td>{nature}</td><td>{sp_line}</td><td>{ko}</td><td>{}–{}</td></tr>",
                num(result, "min_damage"),
                num(result, "max_damage")
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        r#"<article class="table-card" data-tab-panel="all"><h2>All results</h2><div class="table-scroll" tabindex="0" role="region" aria-label="Ranked optimizer results"><table>
<thead><tr><th scope="col">Rank</th><th scope="col">Nature</th><th scope="col">SPs</th><th scope="col">KO chance</th><th scope="col">Damage</th></tr></thead><tbody>{rows}</tbody>
</table></div></article>"#
    )
}

fn final_stats(stats: &Value) -> String {
    let keys = [
        ("HP", "hp"),
        ("Atk", "attack"),
        ("Def", "defense"),
        ("SpA", "special_attack"),
        ("SpD", "special_defense"),
        ("Spe", "speed"),
    ];
    let body = keys
        .into_iter()
        .map(|(label, key)| format!("<span>{label}<b>{}</b></span>", num(stats, key)))
        .collect::<Vec<_>>()
        .join("");
    format!(r#"<div class="final-stats">{body}</div>"#)
}

fn num(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_i64)
        .map(|n| n.to_string())
        .or_else(|| {
            value
                .get(key)
                .and_then(Value::as_u64)
                .map(|n| n.to_string())
        })
        .unwrap_or_else(|| "-".to_owned())
}

fn percent(value: f64) -> String {
    format!("{:.1}%", value * 100.0)
}

fn hidden_sets(mode: Mode) -> String {
    let (attacker_name, defender_name) = match mode {
        Mode::Sequence => ("attacker_set_1", "defender_set"),
        _ => ("attacker_set", "defender_set"),
    };
    let extra = if mode == Mode::Sequence {
        format!(
            r#"<textarea name="attacker_set_2" hidden>{}</textarea>
<input name="move_name_1" value="Iron Head" hidden/>
<input name="move_name_2" value="Giga Drain" hidden/>"#,
            sample_attacker_two()
        )
    } else {
        r#"<input name="mode" value="defensive" hidden/>
<input name="full_spend" value="false" hidden/>"#
            .to_owned()
    };
    format!(
        r#"<textarea name="{attacker_name}" hidden>{attacker}</textarea>
<textarea name="{defender_name}" hidden>{defender}</textarea>
{extra}"#,
        attacker = sample_attacker(),
        defender = sample_defender(),
    )
}

fn chance_controls(mode: Mode) -> String {
    match mode {
        Mode::Ko => r#"<div class="inline-fields">
  <label>Min KO chance{min_ko_select}</label>
  <label>Limit<input name="limit" type="number" min="1" value="10"/></label>
</div>"#
            .replace("{min_ko_select}", &ko_chance_select("min_ko_chance", 16))
            .to_owned(),
        _ => r#"<div class="inline-fields">
  <label>Max KO chance{max_ko_select}</label>
  <label>Limit<input name="limit" type="number" min="1" value="10"/></label>
</div>"#
            .replace("{max_ko_select}", &ko_chance_select("max_ko_chance", 2))
            .to_owned(),
    }
}

fn effect_controls(mode: Mode) -> &'static str {
    match mode {
        Mode::Sequence => {
            r#"<div class="effect-fields">
  <label>Move 1 effect count<input name="move_times_affected_1" type="number" min="0" max="6" step="1" value="0" data-move-effect-count/></label>
  <label>Move 2 effect count<input name="move_times_affected_2" type="number" min="0" max="6" step="1" value="0" data-move-effect-count/></label>
</div>"#
        }
        _ => {
            r#"<label class="effect-field" hidden>Last Respects fainted allies<input name="move_times_affected" type="number" min="0" max="6" step="1" value="0" data-move-effect-count/></label>"#
        }
    }
}

fn ko_chance_select(name: &str, selected_rolls: u8) -> String {
    let options = (0..=16)
        .map(|rolls| {
            let attr = if rolls == selected_rolls {
                " selected"
            } else {
                ""
            };
            let percent = rolls as f32 * 100.0 / 16.0;
            format!(r#"<option value="{rolls}"{attr}>{rolls}/16 ({percent:.2}%)</option>"#)
        })
        .collect::<Vec<_>>()
        .join("");
    format!(r#"<select name="{name}" data-ko-rolls>{options}</select>"#)
}

fn boost_select(prefix: &str, stat: &str, label: &str) -> String {
    let options = (-6..=6)
        .rev()
        .map(|stage| {
            let selected = if stage == 0 { " selected" } else { "" };
            let text = if stage > 0 {
                format!("+{stage}")
            } else if stage == 0 {
                "—".to_owned()
            } else {
                stage.to_string()
            };
            format!(r#"<option value="{stage}"{selected}>{text}</option>"#)
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        r#"<select class="boost-select" aria-label="{prefix} {label} boost" name="{prefix}_{stat}" data-boost-key="{stat}">{options}</select>"#
    )
}

fn sp_heading(label: &str, nature: &str, clear_defender: bool) -> String {
    let clear = if clear_defender {
        r#"<button type="button" class="clear-sps" data-clear-sps aria-label="Clear defender SPs" title="Clear defender SPs">Clear</button>"#
    } else {
        ""
    };
    format!(
        r#"<div class="sp-heading"><div class="boost-hint sp-hint">{label}<span class="sp-budget" data-sp-budget hidden></span>{clear}</div><label class="nature"><span>Nature</span>{nature}</label></div>"#
    )
}

fn stat_table(
    side: &str,
    nature: &str,
    is_optimized: bool,
    clear_defender: bool,
    defaults: [u8; 6],
    named_locks: bool,
) -> String {
    let specs = [
        ("hp", "HP", None, "lock_hp"),
        ("atk", "Atk", Some("attack"), "lock_attack"),
        ("def", "Def", Some("defense"), "lock_defense"),
        ("spa", "SpA", Some("special_attack"), "lock_special_attack"),
        (
            "spd",
            "SpD",
            Some("special_defense"),
            "lock_special_defense",
        ),
        ("spe", "Spe", Some("speed"), "lock_speed"),
    ];
    let rows = specs
        .into_iter()
        .enumerate()
        .map(|(index, (key, label, boost_stat, lock_name))| {
            let sp_cell = if is_optimized {
                format!(
                    r#"<span class="sp-preview-cell"><span class="sp-preview-bar" data-preview-bar="{key}"></span><b data-preview-sp="{key}">–</b></span>"#
                )
            } else {
                let name_attr = if named_locks {
                    format!(r#" name="{lock_name}""#)
                } else {
                    String::new()
                };
                let value = defaults[index];
                let pct = (f32::from(value) / 32.0) * 100.0;
                format!(
                    r#"<span class="sp-edit-cell"><input class="sp-slider" type="range" min="0" max="32" step="1" aria-label="{label} stat points slider" data-sp-slider="{key}" value="{value}" style="--pct: {pct:.1}%"/><input{name_attr} class="sp-number" type="number" min="0" max="32" step="1" aria-label="{label} stat points" data-sp-key="{key}" value="{value}"/><button type="button" class="sp-max-btn" data-sp-max="{key}" title="Toggle 0 / 32 {label} SP">32</button></span>"#
                )
            };
            let boost_cell = match boost_stat {
                Some(stat) => boost_select(side, stat, label),
                None => r#"<span class="boost-na" aria-hidden="true">—</span>"#.to_owned(),
            };
            format!(
                r#"<div class="stat-row" data-stat-row="{key}"><span class="stat-label" data-stat-label="{key}">{label}</span>{sp_cell}{boost_cell}</div>"#
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let label = if is_optimized {
        "Current SPs <span>Input</span>"
    } else {
        "SPs"
    };
    let row_attr = if is_optimized {
        r#" class="stat-table preview-stats""#.to_owned()
    } else {
        format!(r#" class="stat-table display-sps" data-sp-row="{side}""#)
    };
    format!(
        r#"<div class="stats-block">{heading}<div class="stat-table-head"><span>Stat</span><span>SP</span><span>Boost</span></div><div{row_attr}>{rows}</div></div>"#,
        heading = sp_heading(label, nature, clear_defender),
    )
}

fn nature_select(class: &str, selected: Option<&str>) -> String {
    format!(
        r#"<select class="{class}" data-card-nature aria-label="Nature">{}</select>"#,
        nature_options(selected)
    )
}

fn status_select(side: &str, selected: Option<&str>) -> String {
    let statuses = [
        "Healthy",
        "Burned",
        "Paralyzed",
        "Poisoned",
        "Badly Poisoned",
        "Asleep",
        "Drowsy",
        "Frozen",
    ];
    let options = statuses
        .into_iter()
        .map(|status| {
            let attr = if selected == Some(status) {
                " selected"
            } else {
                ""
            };
            format!(r#"<option value="{status}"{attr}>{status}</option>"#)
        })
        .collect::<Vec<_>>()
        .join("");
    format!(r#"<select data-status-select="{side}">{options}</select>"#)
}

fn nature_options(selected: Option<&str>) -> String {
    let natures = [
        ("Any", "Optimize"),
        ("Hardy", "neutral"),
        ("Adamant", "+Atk, -SpA"),
        ("Bold", "+Def, -Atk"),
        ("Brave", "+Atk, -Spe"),
        ("Calm", "+SpD, -Atk"),
        ("Careful", "+SpD, -SpA"),
        ("Gentle", "+SpD, -Def"),
        ("Hasty", "+Spe, -Def"),
        ("Impish", "+Def, -SpA"),
        ("Jolly", "+Spe, -SpA"),
        ("Lax", "+Def, -SpD"),
        ("Lonely", "+Atk, -Def"),
        ("Mild", "+SpA, -Def"),
        ("Modest", "+SpA, -Atk"),
        ("Naive", "+Spe, -SpD"),
        ("Naughty", "+Atk, -SpD"),
        ("Quiet", "+SpA, -Spe"),
        ("Rash", "+SpA, -SpD"),
        ("Relaxed", "+Def, -Spe"),
        ("Sassy", "+SpD, -Spe"),
        ("Timid", "+Spe, -Atk"),
    ];
    natures
        .into_iter()
        .map(|(name, effect)| {
            let attr = if selected == Some(name) {
                " selected"
            } else {
                ""
            };
            format!(r#"<option value="{name}"{attr}>{name} ({effect})</option>"#)
        })
        .collect::<Vec<_>>()
        .join("")
}

fn sample_attacker() -> &'static str {
    "Kingambit @ Black Glasses\nAbility: Defiant\nTera Type: Steel\nAdamant Nature\nSPs: 32 Atk\n- Iron Head\n- Knock Off\n- Sucker Punch\n- Swords Dance"
}

fn sample_attacker_two() -> &'static str {
    "Venusaur @ Miracle Seed\nAbility: Chlorophyll\nTera Type: Grass\nModest Nature\nSPs: 32 HP / 32 SpA / 2 Spe\n- Giga Drain"
}

fn sample_defender() -> &'static str {
    "Floette-Mega @ Floettite\nAbility: Fairy Aura\nLevel: 50\nEVs: 26 HP / 13 Def / 5 SpA / 22 Spe\nTimid Nature\n- Dazzling Gleam\n- Draining Kiss\n- Calm Mind\n- Protect"
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Mode {
    fn title(self) -> &'static str {
        match self {
            Mode::Damage => "Defensive Calculator",
            Mode::Survive => "Defensive Calculator",
            Mode::Sequence => "Defensive Calculator",
            Mode::Ko => "Offensive Calculator",
            Mode::Optimize => "Defensive Calculator",
        }
    }

    fn action(self) -> &'static str {
        match self {
            Mode::Damage => "/damage",
            Mode::Survive => "/survive",
            Mode::Sequence => "/sequence",
            Mode::Ko => "/ko",
            Mode::Optimize => "/optimize",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_optimizer_response_does_not_claim_target_met() {
        let html = render_json_result(Mode::Ko, r#"{"best":null,"matches":[]}"#);
        assert!(html.contains("No matching spread"));
        assert!(!html.contains("Target met"));
    }

    #[test]
    fn server_rendered_rankings_include_every_result() {
        let matches = (1..=20).map(|rank| serde_json::json!({
            "rank": rank, "nature": "Bold", "sp_line": "SPs: 4 HP / 32 Def",
            "total_points": 36, "result": {"ko_chance": 0.0, "min_damage": 25, "max_damage": 30}
        })).collect::<Vec<_>>();
        let html = matches_table(&matches);
        assert_eq!(html.matches("<tr class=").count(), 20);
        // The server-rendered fallback has no result context, so it must not
        // render inert Apply controls; the live table adds them client-side.
        assert!(!html.contains("apply-spread"));
        assert!(html.contains("best-row"));
    }
}
