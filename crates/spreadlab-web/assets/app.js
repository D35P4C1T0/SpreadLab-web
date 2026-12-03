const statOrder = [
  ["hp", "HP"],
  ["atk", "Atk"],
  ["def", "Def"],
  ["spa", "SpA"],
  ["spd", "SpD"],
  ["spe", "Spe"],
];
const natureEffects = {
  Adamant: ["atk", "spa"], Bold: ["def", "atk"], Brave: ["atk", "spe"],
  Calm: ["spd", "atk"], Careful: ["spd", "spa"], Gentle: ["spd", "def"],
  Hasty: ["spe", "def"], Impish: ["def", "spa"], Jolly: ["spe", "spa"],
  Lax: ["def", "spd"], Lonely: ["atk", "def"], Mild: ["spa", "def"],
  Modest: ["spa", "atk"], Naive: ["spe", "spd"], Naughty: ["atk", "spd"],
  Quiet: ["spa", "spe"], Rash: ["spa", "spd"], Relaxed: ["def", "spe"],
  Sassy: ["spd", "spe"], Timid: ["spe", "atk"],
};
let moveTypes = {
  "Iron Head": "Steel",
  "Knock Off": "Dark",
  "Sucker Punch": "Dark",
  "Swords Dance": "Normal",
  "Dazzling Gleam": "Fairy",
  "Draining Kiss": "Fairy",
  "Calm Mind": "Psychic",
  "Protect": "Normal",
};
let speciesTypes = {};
let speciesAbilities = {};
let pokemonList = [];
let speciesList = [];
let speciesForms = new Map();
let itemList = [];
let moveList = [];
let pokemonSearchList = [];
let pokemonOptionSearchList = [];
let itemSearchList = [];
const megaStonePokemon = Object.freeze({
  Abomasite: "Mega Abomasnow",
  Absolite: "Mega Absol",
  "Absolite Z": "Mega Absol Z",
  "Garchompite Z": "Mega Garchomp Z",
  "Lucarionite Z": "Mega Lucario Z",
  Salamencite: "Mega Salamence",
  Golisopite: "Mega Golisopod",
  Baxcalibrite: "Mega Baxcalibur",
  Aerodactylite: "Mega Aerodactyl",
  Aggronite: "Mega Aggron",
  Alakazite: "Mega Alakazam",
  Altarianite: "Mega Altaria",
  Ampharosite: "Mega Ampharos",
  Audinite: "Mega Audino",
  Banettite: "Mega Banette",
  Barbaracite: "Mega Barbaracle",
  Beedrillite: "Mega Beedrill",
  Blastoisinite: "Mega Blastoise",
  Blazikenite: "Mega Blaziken",
  Cameruptite: "Mega Camerupt",
  Chandelurite: "Mega Chandelure",
  "Charizardite X": "Mega Charizard X",
  "Charizardite Y": "Mega Charizard Y",
  Chesnaughtite: "Mega Chesnaught",
  Chimechite: "Mega Chimecho",
  Clefablite: "Mega Clefable",
  Crabominite: "Mega Crabominable",
  Delphoxite: "Mega Delphox",
  Dragalgite: "Mega Dragalge",
  Dragoninite: "Mega Dragonite",
  Drampanite: "Mega Drampa",
  Eelektrossite: "Mega Eelektross",
  Emboarite: "Mega Emboar",
  Excadrite: "Mega Excadrill",
  Falinksite: "Mega Falinks",
  Feraligite: "Mega Feraligatr",
  Floettite: "Mega Floette",
  Froslassite: "Mega Froslass",
  Galladite: "Mega Gallade",
  Garchompite: "Mega Garchomp",
  Gardevoirite: "Mega Gardevoir",
  Gengarite: "Mega Gengar",
  Glalitite: "Mega Glalie",
  Glimmoranite: "Mega Glimmora",
  Golurkite: "Mega Golurk",
  Greninjite: "Mega Greninja",
  Gyaradosite: "Mega Gyarados",
  Hawluchanite: "Mega Hawlucha",
  Heatranite: "Mega Heatran",
  Heracronite: "Mega Heracross",
  Houndoominite: "Mega Houndoom",
  Kangaskhanite: "Mega Kangaskhan",
  Latiasite: "Mega Latias",
  Latiosite: "Mega Latios",
  Lopunnite: "Mega Lopunny",
  Lucarionite: "Mega Lucario",
  Malamarite: "Mega Malamar",
  Manectite: "Mega Manectric",
  Mawilite: "Mega Mawile",
  Medichamite: "Mega Medicham",
  Meganiumite: "Mega Meganium",
  Meowsticite: "Mega Meowstic",
  Metagrossite: "Mega Metagross",
  Pidgeotite: "Mega Pidgeot",
  Pinsirite: "Mega Pinsir",
  Pyroarite: "Mega Pyroar",
  "Raichunite X": "Mega Raichu X",
  "Raichunite Y": "Mega Raichu Y",
  Sablenite: "Mega Sableye",
  Sceptilite: "Mega Sceptile",
  Scizorite: "Mega Scizor",
  Scolipite: "Mega Scolipede",
  Scovillainite: "Mega Scovillain",
  Scraftinite: "Mega Scrafty",
  Sharpedonite: "Mega Sharpedo",
  Skarmorite: "Mega Skarmory",
  Slowbronite: "Mega Slowbro",
  Staraptite: "Mega Staraptor",
  Starminite: "Mega Starmie",
  Steelixite: "Mega Steelix",
  Swampertite: "Mega Swampert",
  Tatsugirinite: "Mega Tatsugiri",
  Tyranitarite: "Mega Tyranitar",
  Venusaurite: "Mega Venusaur",
  Victreebelite: "Mega Victreebel",
  // Retain imports saved with the previous catalog spellings.
  Barbaracleite: "Mega Barbaracle",
  Dragalgeite: "Mega Dragalge",
  Mawileite: "Mega Mawile",
  Sceptileite: "Mega Sceptile",
  Scolipedeite: "Mega Scolipede",
  Scraftyite: "Mega Scrafty",
  Staraptorite: "Mega Staraptor",
});
const storageKey = "spreadlab.webui.state.v1";
const savedSetsKey = "spreadlab.webui.savedSets.v1";
let restoredState = null;
let builtInSets = [];
let savedSets = [];
let builtInSetsByPokemon = new Map();
let savedSetsByPokemon = new Map();

const setdexStatLabels = Object.freeze({ hp: "HP", at: "Atk", df: "Def", sa: "SpA", sd: "SpD", sp: "Spe" });

function setdexPresetText(pokemon, set) {
  const item = set.item && normalizeName(set.item) !== "none" ? ` @ ${set.item}` : "";
  const lines = [`${pokemon}${item}`];
  const ability = set.ability || primaryAbility(pokemon);
  if (ability) lines.push(`Ability: ${ability}`);
  const points = Object.entries(set.sps || {})
    .filter(([key, value]) => setdexStatLabels[key] && Number(value) > 0)
    .map(([key, value]) => `${Number(value)} ${setdexStatLabels[key]}`);
  lines.push(`SPs: ${points.length ? points.join(" / ") : "0 HP"}`);
  if (set.nature) lines.push(`${set.nature} Nature`);
  for (const move of set.moves || []) if (move) lines.push(`- ${move}`);
  return setToMegaFormFromItem(lines.join("\n"));
}

function setToMegaFormFromItem(text) {
  const parsed = parseSet(text);
  const mappedMega = megaStonePokemon[parsed.item];
  if (!mappedMega) return text;
  const megaSpecies = canonicalSpeciesName(mappedMega);
  if (!speciesList.includes(megaSpecies)) return text;
  const base = baseSpeciesName(canonicalSpeciesName(parsed.name));
  if (normalizeName(baseSpeciesName(megaSpecies)) !== normalizeName(base)) return text;
  let updated = setFirstLineSpecies(text, megaSpecies);
  updated = replaceOrInsertLine(updated, /^Ability:/i, `Ability: ${primaryAbility(megaSpecies) || parsed.ability || "None"}`);
  return updated;
}

function loadSetdexPresets() {
  if (typeof SETDEX_GEN10 !== "object" || !SETDEX_GEN10) return [];
  return Object.entries(SETDEX_GEN10).flatMap(([pokemon, sets]) =>
    Object.entries(sets).map(([setName, set]) => {
      const canonical = canonicalSpeciesName(pokemon);
      return {
        id: `gen10:${normalizeName(pokemon)}:${normalizeName(setName)}`,
        name: setName,
        pokemon: canonical,
        text: setdexPresetText(canonical, { ...set, ability: set.ability || primaryAbility(pokemon) }),
      };
    }),
  );
}

function loadCommonPresets() {
  if (typeof COMMON_SETS !== "object" || !Array.isArray(COMMON_SETS.sets)) return [];
  return COMMON_SETS.sets.map(set => {
    const pokemon = canonicalSpeciesName(set.pokemon);
    return {
      id: `common:${COMMON_SETS.regulation}:${normalizeName(set.pokemon)}`,
      name: `#${set.rank} · ${set.usage.toFixed(2)}% usage · ${COMMON_SETS.regulation} ${COMMON_SETS.month}`,
      pokemon,
      text: setdexPresetText(pokemon, set),
    };
  });
}

function parseSet(text) {
  const lines = text.split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  const [rawName = "Unknown", rawItem = "None"] = (lines[0] || "Unknown").split("@").map((part) => part.trim());
  const data = { name: rawName, item: rawItem || "None", ability: "None", abilityOn: null, abilityEnabled: null, status: "Healthy", nature: "Hardy", moves: [], sps: {} };
  for (const line of lines.slice(1)) {
    if (line.startsWith("Ability:")) data.ability = line.replace("Ability:", "").trim();
    else if (/^Ability Enabled:/i.test(line)) data.abilityEnabled = parseBool(line.replace(/^Ability Enabled:/i, "").trim());
    else if (/^Ability On:/i.test(line)) data.abilityOn = parseBool(line.replace(/^Ability On:/i, "").trim());
    else if (/^Status:/i.test(line)) data.status = displayStatus(line.replace(/^Status:/i, "").trim());
    else if (line.endsWith("Nature")) data.nature = line.replace("Nature", "").trim();
    else if (/^(SPs|EVs):/i.test(line)) {
      for (const part of line.replace(/^(SPs|EVs):/i, "").split("/")) {
        const match = part.trim().match(/^(\d+)\s+(HP|Atk|Def|SpA|SpD|Spe)$/i);
        if (match) data.sps[match[2].toLowerCase()] = Number(match[1]);
      }
    } else if (line.startsWith("-")) data.moves.push(line.replace(/^-+\s*/, ""));
  }
  return data;
}

function stripAbilityEnabled(text) {
  return text.replace(/^\s*Ability Enabled:.*(?:\r?\n|$)/gim, "");
}

function normalizedSetText(text) {
  return stripAbilityEnabled(text)
    .replace(/^Floette-Mega(?=\s|$)/gim, "Mega Floette");
}

function abilityEnabled(cardKey) {
  return document.querySelector(`[data-set-card="${cardKey}"] [data-ability-toggle]`)?.checked ?? true;
}

function setWithStatus(text, cardKey) {
  const status = document.querySelector(`[data-set-card="${cardKey}"] [data-status-select]`)?.value || "Healthy";
  if (normalizeName(status) === "healthy") return text.replace(/^Status:.*\n?/gim, "");
  return replaceOrInsertAfter(text, /^Status:/i, `Status: ${status}`, /^Ability On:|^Ability:/i);
}

function buildSpsLine(card) {
  const parts = [];
  for (const [key, label] of statOrder) {
    const input = card.querySelector(`[data-sp-key="${key}"]`);
    const value = Number(input?.value || 0);
    if (value > 0) parts.push(`${value} ${label}`);
  }
  return parts.length ? `SPs: ${parts.join(" / ")}` : "SPs: 0 HP";
}

function replaceOrInsertLine(text, matcher, replacement) {
  const lines = text.split(/\r?\n/);
  const index = lines.findIndex((line) => matcher.test(line.trim()));
  if (index >= 0) lines[index] = replacement;
  else lines.splice(Math.min(3, lines.length), 0, replacement);
  return lines.join("\n");
}

function replaceOrInsertAfter(text, matcher, replacement, afterMatcher) {
  const lines = text.split(/\r?\n/);
  const index = lines.findIndex((line) => matcher.test(line.trim()));
  if (index >= 0) lines[index] = replacement;
  else {
    const after = lines.findIndex((line) => afterMatcher.test(line.trim()));
    lines.splice(after >= 0 ? after + 1 : Math.min(2, lines.length), 0, replacement);
  }
  return lines.join("\n");
}

function rewriteCardSet(card) {
  const editor = card.querySelector(".raw-editor");
  if (!editor) return;
  const nature = card.querySelector("[data-card-nature]")?.value;
  let text = card.querySelector("[data-sp-key]")
    ? replaceOrInsertLine(editor.value, /^SPs:/i, buildSpsLine(card))
    : editor.value;
  if (nature && nature !== "Any") text = replaceOrInsertLine(text, / Nature$/i, `${nature} Nature`);
  editor.value = text;
  delete card.dataset.activeSavedSet;
  syncRawEditor(editor);
  refreshSetLibrary(card);
}

function renderCard(card, parsed) {
  const name = card.querySelector('[data-field="name"]');
  if (name) name.textContent = parsed.name;
  const selector = card.querySelector("[data-pokemon-selector]");
  if (selector && document.activeElement !== selector) selector.value = parsed.name;
  const choice = card.querySelector("[data-pokemon-choice]");
  const baseName = baseSpeciesName(parsed.name);
  if (choice) choice.replaceChildren(document.createTextNode(baseName));
  syncFormSelector(card, parsed.name);
  syncAbilitySelector(card, parsed);
  const itemSelector = card.querySelector("[data-item-selector]");
  if (itemSelector && document.activeElement !== itemSelector) itemSelector.value = parsed.item;
  const itemChoice = card.querySelector("[data-item-choice]");
  if (itemChoice) itemChoice.replaceChildren(document.createTextNode(parsed.item));
  renderTypes(card, parsed.name);
  card.querySelector('[data-field="ability"]')?.replaceChildren(document.createTextNode(parsed.ability));
  syncAbilityTerrain(card, parsed);
  card.querySelector('[data-field="item"]')?.replaceChildren(document.createTextNode(parsed.item));
  const itemSprite = card.querySelector("[data-item-sprite]");
  if (itemSprite) {
    itemSprite.dataset.itemSprite = parsed.item;
    itemSprite.alt = parsed.item;
    itemSprite.src = `/api/item-sprite/${encodeURIComponent(parsed.item || "None")}`;
  }

  const nature = card.querySelector("[data-card-nature]");
  if (nature && nature.value !== "Any" && [...nature.options].some((option) => option.value === parsed.nature)) nature.value = parsed.nature;
  const status = card.querySelector("[data-status-select]");
  if (status && [...status.options].some((option) => option.value === parsed.status)) status.value = parsed.status;

  const img = card.querySelector("[data-sprite-name]");
  if (img) {
    img.dataset.spriteName = parsed.name;
    img.alt = `${parsed.name} sprite`;
    img.onerror = () => {
      if (img.dataset.fallbackApplied) return;
      img.dataset.fallbackApplied = "true";
      img.src = "/api/sprite/__missingno?v=static-1";
    };
    delete img.dataset.fallbackApplied;
    img.src = `/api/sprite/${encodeURIComponent(parsed.name)}?v=static-1`;
  }

  const moves = card.querySelector('[data-field="moves"]');
  if (moves) {
    const crits = new Map([...moves.querySelectorAll("[data-crit-move]")].map(input => [input.dataset.critMove, input.checked]));
    if (!parsed.moves.length) {
      moves.innerHTML = `<div class="empty-moves">No moves selected</div>`;
    } else {
    const moveInput = document.querySelector('[name="move_name"]');
    const selectedMove = card.dataset.setCard === "attacker" && moveInput?.value
      ? moveInput.value
      : parsed.moves[0];
    moves.innerHTML = parsed.moves.map((move) => {
      const type = moveType(move);
      const icon = type === "Unknown" ? "" : `<img src="/assets/type-icons/${escapeAttr(type.toLowerCase())}.svg" alt="" aria-hidden="true"/>`;
      return `<div class="move ${move === selectedMove ? "selected" : ""}" data-move="${escapeAttr(move)}"><button class="move-select" type="button"><span class="move-name">${escapeHtml(move)}</span><span class="move-type-badge ${typeClass(type)}" aria-label="${escapeAttr(type)} type">${icon}<span class="move-type-name">${escapeHtml(type)}</span></span></button><label class="crit-toggle"><input type="checkbox" data-crit-move="${escapeAttr(move)}" ${crits.get(move) ? "checked" : ""}/>Crit</label><button class="move-delete" type="button" data-delete-move="${escapeAttr(move)}" aria-label="Delete ${escapeAttr(move)}"><svg aria-hidden="true" viewBox="0 0 16 16"><path d="M3 4h10M6 2h4l1 2H5l1-2Zm-1 4v7h6V6M7 7v4m2-4v4"/></svg></button></div>`;
    }).join("");
    if (card.dataset.setCard === "attacker") setSelectedMove(selectedMove);
    }
  }
  if (card.dataset.setCard === "attacker") renderMoveSelector();

  for (const [key] of statOrder) {
    const value = parsed.sps[key] || 0;
    card.querySelectorAll(`[data-sp-key="${key}"]`).forEach((input) => {
      input.value = value;
    });
    card.querySelectorAll(`[data-preview-sp="${key}"]`).forEach((cell) => {
      cell.textContent = value;
      cell.classList.toggle("is-modified", value !== 0);
    });
  }
  applyNatureClasses(card);
  syncToggleLabels();
  syncStatPresentation();
}

async function loadMoveTypes() {
  try {
    const response = await fetch("/api/move-types");
    if (!response.ok) return;
    moveTypes = { ...moveTypes, ...(await response.json()) };
  } catch (_) {}
}

async function loadSpeciesTypes() {
  try {
    const response = await fetch("/api/species-types");
    if (!response.ok) return;
    const data = await response.json();
    speciesTypes = Object.fromEntries(Object.entries(data).map(([name, types]) => [normalizeName(name), types]));
  } catch (_) {}
}

async function loadSpeciesAbilities() {
  try {
    const response = await fetch("/api/species-abilities");
    if (!response.ok) return;
    const data = await response.json();
    speciesAbilities = Object.fromEntries(Object.entries(data).map(([name, abilities]) => [normalizeName(name), abilities]));
  } catch (_) {}
}

async function loadPokemonList() {
  try {
    const response = await fetch("/api/pokemon-list");
    if (!response.ok) return;
    const data = await response.json();
    setPokemonList(data);
  } catch (_) {}
}

async function loadItemList() {
  try {
    const response = await fetch("/api/item-list");
    if (!response.ok) return;
    const data = await response.json();
    setItemList(data);
  } catch (_) {}
}

async function loadMoveList() {
  try {
    const response = await fetch("/api/meta");
    if (!response.ok) return;
    const data = await response.json();
    moveList = sortedUniqueNames(data.moves || []);
    renderMoveSelector();
  } catch (_) {}
}

function renderMoveSelector() {
  const select = document.querySelector("[data-move-selector]");
  if (!select) return;
  if (!select.options.length) select.add(new Option("Add a Move", ""));
  select.options[0].value = "";
  select.options[0].text = "Add a Move";
  select.value = "";
  select.disabled = false;
  if (!moveList.length) return;
  const currentMoves = parseSet(document.querySelector('[data-set-card="attacker"] .raw-editor')?.value || "").moves;
  const available = moveList.filter((move) => !currentMoves.includes(move));
  // Keep unchanged options mounted: rebuilding the full catalog stalls card edits.
  const wanted = new Set(available);
  const existing = new Map([...select.options].slice(1).map(option => [option.value, option]));
  for (const [move, option] of existing) {
    if (!wanted.has(move)) option.remove();
  }
  let previous = select.options[0];
  for (const move of available) {
    const option = existing.get(move) || new Option(move, move);
    if (previous.nextElementSibling !== option) select.insertBefore(option, previous.nextElementSibling);
    previous = option;
  }
  select.value = "";
}

function setPokemonList(data) {
  speciesList = sortedUniqueNames(data);
  const canonicalKeys = new Set(speciesList.map(normalizeName));
  speciesForms = new Map();
  for (const species of speciesList) {
    const base = baseSpeciesName(species, canonicalKeys);
    if (!speciesForms.has(base)) speciesForms.set(base, []);
    speciesForms.get(base).push(species);
  }
  pokemonList = [...speciesForms.keys()].sort((a, b) => a.localeCompare(b));
  pokemonSearchList = pokemonList.map((name) => ({ name, key: normalizeName(name) }));
  rebuildPokemonOptionSearchList();
}

function baseSpeciesName(species, canonicalKeys = new Set(speciesList.map(normalizeName))) {
  if (species.startsWith("Mega ")) {
    let base = species.slice(5).replace(/ [XYZ]$/, "");
    if (canonicalKeys.has(normalizeName(base))) return base;
    return base;
  }
  const parenthetical = species.match(/^(.+?) \(.+\)$/);
  return parenthetical ? parenthetical[1] : species;
}

function defaultSpeciesForBase(base) {
  const forms = speciesForms.get(base) || [];
  const exact = forms.find((name) => normalizeName(name) === normalizeName(base));
  if (exact) return exact;
  const defaults = {
    Aegislash: "Aegislash (Shield Forme)", Alcremie: "Alcremie (Vanilla Cream)", Basculegion: "Basculegion (Male)",
    Castform: "Castform (Normal)", Floette: "Floette (Eternal Flower)", Florges: "Florges (Red Flower)", Furfrou: "Furfrou (Natural Form)",
    Gourgeist: "Gourgeist (Medium Variety)", Lycanroc: "Lycanroc (Midday Form)", Maushold: "Maushold (Family of Three)",
    Meowstic: "Meowstic (Male)", Mimikyu: "Mimikyu (Disguised Form)", Morpeko: "Morpeko (Full Belly Mode)",
    Palafin: "Palafin (Zero Form)", Polteageist: "Polteageist (Phony Form)", Sinistcha: "Sinistcha (Unremarkable Form)",
    Vivillon: "Vivillon (Icy Snow Pattern)",
    Indeedee: "Indeedee (Male)", Toxtricity: "Toxtricity (Amped Form)", Squawkabilly: "Squawkabilly (Green Plumage)",
    Tatsugiri: "Tatsugiri (Curly Form)",
  };
  if (forms.includes(defaults[base])) return defaults[base];
  const preferred = ["normal", "shieldforme", "middayform", "disguisedform", "naturalform", "male", "zeroform", "fullbellymode", "phonyform", "unremarkableform", "mediumvariety", "vanillacream", "redflower"];
  return forms.find((name) => preferred.some((suffix) => normalizeName(name).endsWith(suffix))) || forms[0] || base;
}

function canonicalSpeciesName(name) {
  const exact = speciesList.find((species) => normalizeName(species) === normalizeName(name));
  if (exact) return exact;
  const mega = speciesList.find(species => megaPokemonNameVariants(species).some(variant => normalizeName(variant) === normalizeName(name)));
  if (mega) return mega;
  const aliases = {
    floetteeternal: "Floette (Eternal Flower)", aegislashshield: "Aegislash (Shield Forme)", aegislashblade: "Aegislash (Blade Forme)",
    meowsticf: "Meowstic (Female)", basculegionf: "Basculegion (Female)", mausholdfour: "Maushold (Family of Four)", palafinhero: "Palafin (Hero Form)",
    raichualola: "Raichu (Alolan)", ninetalesalola: "Ninetales (Alolan)", arcaninehisui: "Arcanine (Hisuian)", slowbrogalar: "Slowbro (Galarian)",
    taurospaldeacombat: "Tauros (Paldean Combat Breed)", taurospaldeaaqua: "Tauros (Paldean Aqua Breed)", taurospaldeablaze: "Tauros (Paldean Blaze Breed)",
    typhlosionhisui: "Typhlosion (Hisuian)", slowkinggalar: "Slowking (Galarian)", samurotthisui: "Samurott (Hisuian)", zoroarkhisui: "Zoroark (Hisuian)",
    stunfiskgalar: "Stunfisk (Galarian)", goodrahisui: "Goodra (Hisuian)", avalugghisui: "Avalugg (Hisuian)", decidueyehisui: "Decidueye (Hisuian)",
    rotomheat: "Rotom (Heat)", rotomwash: "Rotom (Wash)", rotomfrost: "Rotom (Frost)", rotomfan: "Rotom (Fan)", rotommow: "Rotom (Mow)",
    gourgeistsmall: "Gourgeist (Small Variety)", gourgeistlarge: "Gourgeist (Large Variety)", gourgeistsuper: "Gourgeist (Jumbo Variety)",
    lycanrocmidday: "Lycanroc (Midday Form)", lycanrocmidnight: "Lycanroc (Midnight Form)", lycanrocdusk: "Lycanroc (Dusk Form)",
    persianalola: "Persian (Alolan)", toxtricityamped: "Toxtricity (Amped Form)", toxtricitylowkey: "Toxtricity (Low Key Form)",
    indeedeem: "Indeedee (Male)", indeedeef: "Indeedee (Female)",
    squawkabillygreen: "Squawkabilly (Green Plumage)", squawkabillyblue: "Squawkabilly (Blue Plumage)",
    squawkabillyyellow: "Squawkabilly (Yellow Plumage)", squawkabillywhite: "Squawkabilly (White Plumage)",
    tatsugiricurly: "Tatsugiri (Curly Form)", tatsugiridroopy: "Tatsugiri (Droopy Form)", tatsugiristretchy: "Tatsugiri (Stretchy Form)",
    greninjabond: "Greninja (Battle Bond)", greninjabattlebond: "Greninja (Battle Bond)",
    morpekohangry: "Morpeko (Hangry Mode)",
  };
  const alias = aliases[normalizeName(name)];
  if (alias && speciesList.includes(alias)) return alias;
  const base = pokemonList.find((candidate) => normalizeName(candidate) === normalizeName(name));
  return base ? defaultSpeciesForBase(base) : name;
}

function setItemList(data) {
  itemList = sortedUniqueNames(data);
  itemSearchList = itemList.map((name) => ({ name, key: normalizeName(name) }));
}

function sortedUniqueNames(data) {
  return [...new Set(data.filter(Boolean))].sort((a, b) => a.localeCompare(b));
}

function primaryAbility(name) {
  const abilities = speciesAbilities[normalizeName(name)] || speciesAbilities[normalizeName(megaAlias(name))] || [];
  return abilities[0] || "";
}

function renderTypes(card, name) {
  const target = card.querySelector('[data-field="types"]');
  if (!target) return;
  const types = speciesTypes[normalizeName(name)] || speciesTypes[normalizeName(megaAlias(name))] || [];
  if (!types.length) {
    delete card.dataset.primaryType;
    target.innerHTML = `<span class="type type-unknown">Unknown</span>`;
    return;
  }
  card.dataset.primaryType = String(types[0]).toLowerCase().replace(/[^a-z0-9]+/g, "-");
  target.innerHTML = types.map((type) => pokemonTypeIcon(type)).join("");
}

function pokemonTypeIcon(type) {
  const safeType = String(type || "Unknown");
  return `<span class="pokemon-type-icon ${typeClass(safeType)}" data-type="${escapeAttr(safeType)}" title="${escapeAttr(safeType)}" aria-label="${escapeAttr(safeType)} type">${escapeHtml(safeType)}</span>`;
}

function moveType(move) {
  return moveTypes[move] || "Unknown";
}

function typeClass(type) {
  return `type-badge type-${String(type).toLowerCase().replace(/[^a-z0-9]+/g, "-")}`;
}

function setSelectedMove(moveName) {
  if (!moveName) return;
  const moveInput = document.querySelector('[name="move_name"]');
  if (moveInput) moveInput.value = moveName;
  document.querySelectorAll(".move").forEach((node) => {
    node.classList.toggle("selected", node.dataset.move === moveName);
    node.querySelector(".move-select")?.setAttribute("aria-pressed", String(node.dataset.move === moveName));
  });
  syncMoveEffectField(moveName);
}

function syncMoveEffectField(moveName) {
  const field = document.querySelector(".effect-field");
  const input = document.querySelector('[name="move_times_affected"]');
  const show = normalizeName(moveName) === "lastrespects";
  if (field) field.hidden = !show;
  if (input && !show) input.value = "0";
}

function syncRawEditor(editor) {
  const legacyEnabled = parseSet(editor.value).abilityEnabled;
  if (legacyEnabled != null) {
    setChecked(`[data-set-card="${editor.closest("[data-set-card]").dataset.setCard}"] [data-ability-toggle]`, legacyEnabled);
  }
  const cleanText = stripAbilityEnabled(editor.value);
  if (cleanText !== editor.value) editor.value = cleanText;
  syncRawEditorValue(editor);
  const wasFocused = document.activeElement === editor;
  const selectionStart = editor.selectionStart;
  const selectionEnd = editor.selectionEnd;
  const card = editor.closest("[data-set-card]");
  if (card) renderCard(card, parseSet(editor.value));
  if (wasFocused) {
    const max = editor.value.length;
    editor.setSelectionRange(Math.min(selectionStart, max), Math.min(selectionEnd, max));
  }
}

function syncRawEditorValue(editor) {
  const hidden = document.querySelector(`[name="${editor.dataset.hiddenTarget}"]`);
  if (hidden) hidden.value = editor.value;
}

function applyNatureClasses(card) {
  const nature = card.querySelector("[data-card-nature]")?.value || "Hardy";
  const [boost, nerf] = natureEffects[nature] || [];
  card.querySelectorAll("[data-sp-key], [data-preview-sp], [data-stat-label]").forEach((node) => {
    const stat = node.dataset.spKey || node.dataset.previewSp || node.dataset.statLabel;
    node.classList.toggle("nature-boost", stat === boost);
    node.classList.toggle("nature-nerf", stat === nerf);
  });
}

function syncAuroraVeilWeather(changedInput) {
  const veil = document.querySelector('[name="defender_aurora_veil"]');
  if (!veil) return;
  if (changedInput === veil && veil.checked) setRadio("weather", "Snow");
  syncToggleLabels();
}

function initToggles() {
  syncAuroraVeilWeather();
  document.querySelectorAll("[data-toggle-group] label").forEach((label) => {
    const input = label.querySelector("input");
    const sync = () => label.classList.toggle("is-on", input.checked);
    sync();
    input.addEventListener("change", () => {
      syncAuroraVeilWeather(input);
      delete input.dataset.auto;
      if (input.type === "radio") {
        document.querySelectorAll(`input[name="${input.name}"]`).forEach((peer) => {
          peer.closest("label")?.classList.toggle("is-on", peer.checked);
        });
      } else sync();
      saveState();
      autoRun();
    });
  });
}

function initSpBoxes() {
  document.querySelectorAll("[data-clear-sps]").forEach((button) => {
    button.addEventListener("click", () => {
      const card = button.closest("[data-set-card]");
      const editor = card?.querySelector(".raw-editor");
      if (!editor) return;
      editor.value = replaceOrInsertLine(editor.value, /^(SPs|EVs):/i, fullSpsLine({}));
      resetCardTraining(card);
      delete card.dataset.activeSavedSet;
      syncRawEditor(editor);
      refreshSetLibrary(card);
      saveState();
      autoRun();
    });
  });

  document.querySelectorAll("[data-sp-key]").forEach((input) => {
    input.addEventListener("input", () => {
      input.value = Math.max(0, Math.min(32, Number(input.value || 0)));
      const card = input.closest("[data-set-card]");
      if (!card) return;
      card.querySelectorAll(`[data-sp-key="${input.dataset.spKey}"]`).forEach((peer) => {
        if (peer !== input) peer.value = input.value;
      });
      rewriteCardSet(card);
      saveState();
      autoRun();
    });
  });

  document.querySelectorAll("[data-sp-slider]").forEach((slider) => {
    slider.addEventListener("input", () => {
      const card = slider.closest("[data-set-card]");
      const key = slider.dataset.spSlider;
      const input = card?.querySelector(`[data-sp-key="${key}"]`);
      if (!card || !input) return;
      input.value = slider.value;
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
  });

  document.querySelectorAll("[data-sp-max]").forEach((button) => {
    button.addEventListener("click", () => {
      const card = button.closest("[data-set-card]");
      const key = button.dataset.spMax;
      const input = card?.querySelector(`[data-sp-key="${key}"]`);
      if (!card || !input) return;
      input.value = Number(input.value || 0) >= 32 ? "0" : "32";
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
  });
}

function initBoostBoxes() {
  document.querySelectorAll("[data-boost-key]").forEach((input) => {
    const commit = () => {
      delete input.dataset.auto;
      delete input.dataset.base;
      if (input.value === "" || input.value === "-") return;
      input.value = Math.max(-6, Math.min(6, Number(input.value || 0)));
      syncStatPresentation();
      saveState();
      autoRun();
    };
    input.addEventListener("change", commit);
    if (input.tagName !== "SELECT") {
      input.addEventListener("input", commit);
      input.addEventListener("blur", () => {
        const parsed = Number(input.value);
        input.value = Number.isFinite(parsed) ? Math.max(-6, Math.min(6, parsed)) : 0;
        syncStatPresentation();
        saveState();
        autoRun();
      });
    }
  });
}

function initAbilityToggles() {
  document.querySelectorAll("[data-ability-toggle]").forEach((toggle) => {
    toggle.addEventListener("change", () => {
      const card = toggle.closest("[data-set-card]");
      const editor = card?.querySelector(".raw-editor");
      if (!card || !editor) return;
      delete card.dataset.activeSavedSet;
      syncRawEditor(editor);
      refreshSetLibrary(card);
      syncToggleLabels();
      saveState();
      autoRun();
    });
  });
}

function natureForStat(current, stat, lower) {
  if (!statOrder.some(([key]) => key === stat) || stat === "hp") return current;
  const [boost, nerf] = natureEffects[current] || [];
  const previous = lower ? nerf : boost;
  let opposite = lower ? boost : nerf;
  if (!opposite || opposite === stat) {
    opposite = previous && previous !== stat ? previous : (stat === "atk" ? "spa" : "atk");
  }
  return Object.keys(natureEffects).find((nature) => {
    const pair = natureEffects[nature];
    return pair[lower ? 1 : 0] === stat && pair[lower ? 0 : 1] === opposite;
  }) || current;
}

function initNatures() {
  document.querySelectorAll("[data-sp-row], .preview-stats").forEach((row) => {
    row.title = "Ctrl+Click: boost stat · Alt+Click: lower stat · HP is unaffected by nature";
    // macOS converts Control-click into a context menu; handle its press too.
    row.addEventListener("contextmenu", (event) => {
      if (event.ctrlKey) event.preventDefault();
    });
    row.addEventListener("mousedown", (event) => {
      if (event.button !== 0 || event.ctrlKey === event.altKey) return;
      const cell = event.target.closest("[data-sp-key], .preview-stats > span");
      const stat = cell?.dataset.spKey || cell?.querySelector("[data-preview-sp]")?.dataset.previewSp;
      if (!stat) return;
      event.preventDefault();
      const select = row.closest("[data-set-card]")?.querySelector("[data-card-nature]");
      if (!select) return;
      const nature = natureForStat(select.value, stat, event.altKey);
      if (nature === select.value) return;
      select.value = nature;
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
  });
  document.querySelectorAll("[data-card-nature]").forEach((select) => {
    select.addEventListener("change", () => {
      const card = select.closest("[data-set-card]");
      if (card) rewriteCardSet(card);
      saveState();
      autoRun();
    });
  });
}

function initStatuses() {
  document.querySelectorAll("[data-status-select]").forEach((select) => {
    select.addEventListener("change", () => {
      const card = select.closest("[data-set-card]");
      const editor = card?.querySelector(".raw-editor");
      if (!card || !editor) return;
      editor.value = setWithStatus(editor.value, card.dataset.setCard);
      delete card.dataset.activeSavedSet;
      syncRawEditor(editor);
      refreshSetLibrary(card);
      saveState();
      autoRun();
    });
  });
}

function initRawEditors() {
  document.querySelectorAll(".raw-editor").forEach((editor) => {
    syncRawEditor(editor);
    let renderTimer = null;
    editor.addEventListener("input", () => {
      const card = editor.closest("[data-set-card]");
      if (card) {
        delete card.dataset.activeSavedSet;
        refreshSetLibrary(card);
      }
      // The raw editor delays its own recalculation; the displayed rows and their
      // apply actions must still go stale immediately so a stale Apply cannot
      // overwrite what the user is typing.
      invalidateWorkflow();
      syncRawEditorValue(editor);
      saveState();
      clearTimeout(renderTimer);
      renderTimer = setTimeout(() => {
        syncRawEditor(editor);
        autoRun();
      }, 350);
    });
    editor.addEventListener("blur", () => {
      clearTimeout(renderTimer);
      syncRawEditor(editor);
      autoRun();
    });
  });
  document.querySelectorAll(".raw-toggle").forEach((button) => {
    button.addEventListener("click", () => {
      const card = button.closest("[data-set-card]");
      const expanded = card?.classList.toggle("show-raw") || false;
      button.setAttribute("aria-expanded", String(expanded));
      if (expanded) card?.querySelector(".raw-editor")?.focus();
    });
  });
}

function refreshBuiltInSets() {
  const initialSets = [...document.querySelectorAll("[data-set-card] .raw-editor")]
    .map((editor) => {
      const text = editor.defaultValue.trim();
      const pokemon = parseSet(text).name;
      return { id: `builtin:${normalizeName(pokemon)}`, name: `${pokemon} · Common`, pokemon, text };
    })
    .filter((entry, index, all) => entry.pokemon && all.findIndex((candidate) => candidate.id === entry.id) === index);
  builtInSets = [...loadSetdexPresets(), ...loadCommonPresets(), ...initialSets].filter(
    (entry, index, all) => all.findIndex((candidate) => candidate.id === entry.id) === index,
  );
  rebuildSetIndexes();
}

function initSetLibraries() {
  savedSets = loadSavedSets();
  refreshBuiltInSets();

  document.querySelectorAll("[data-set-card]").forEach((card) => {
    refreshSetLibrary(card);
    card.querySelector("[data-save-set]")?.addEventListener("click", () => openSaveSetRow(card));
    card.querySelector("[data-cancel-save]")?.addEventListener("click", () => closeSaveSetRow(card));
    card.querySelector("[data-confirm-save]")?.addEventListener("click", () => saveCurrentSet(card));
    card.querySelector("[data-save-set-name]")?.addEventListener("keydown", (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        saveCurrentSet(card);
      }
      if (event.key === "Escape") closeSaveSetRow(card);
    });
    card.querySelector("[data-delete-set]")?.addEventListener("click", () => deleteCurrentSavedSet(card));
  });
}

function loadSavedSets() {
  try {
    const parsed = JSON.parse(localStorage.getItem(savedSetsKey) || "[]");
    return Array.isArray(parsed) ? parsed.filter((entry) => entry?.id && entry?.name && entry?.pokemon && entry?.text)
      .map(entry => ({ ...entry, abilityEnabled: entry.abilityEnabled ?? parseSet(entry.text).abilityEnabled ?? true, text: stripAbilityEnabled(entry.text) })) : [];
  } catch (_) {
    return [];
  }
}

function persistSavedSets() {
  localStorage.setItem(savedSetsKey, JSON.stringify(savedSets));
  rebuildSetIndexes();
}

function setsForPokemon(pokemon) {
  const key = normalizeName(baseSpeciesName(canonicalSpeciesName(pokemon)));
  return {
    builtIn: builtInSetsByPokemon.get(key) || [],
    saved: savedSetsByPokemon.get(key) || [],
  };
}

function rebuildSetIndexes() {
  builtInSetsByPokemon = indexSetsByPokemon(builtInSets);
  savedSetsByPokemon = indexSetsByPokemon(savedSets);
  rebuildPokemonOptionSearchList();
}

function indexSetsByPokemon(sets) {
  const index = new Map();
  for (const set of sets) {
    const key = normalizeName(baseSpeciesName(canonicalSpeciesName(set.pokemon)));
    if (!index.has(key)) index.set(key, []);
    index.get(key).push(set);
  }
  return index;
}

function rebuildPokemonOptionSearchList() {
  pokemonOptionSearchList = pokemonSearchList.flatMap(({ name, key }) => {
    const builtIns = (builtInSetsByPokemon.get(key) || []).map((set) => ({
      name: `${name} (${set.name})`, pokemon: name, setName: set.name, setId: set.id,
      key: normalizeName(`${name} ${set.name}`),
    }));
    const saved = (savedSetsByPokemon.get(key) || []).map((set) => ({
      name: `${name} (${set.name})`, pokemon: name, setName: `★ ${set.name}`, setId: set.id,
      key: normalizeName(`${name} ${set.name}`), saved: true,
    }));
    return [{ name, pokemon: name, key }, ...builtIns, ...saved, {
      name: `${name} (Blank Set)`, pokemon: name, setName: "Blank Set", setId: "blank", key: `${key}blankset`,
    }];
  });
  document.querySelectorAll?.("[data-pokemon-options]").forEach((node) => delete node.dataset.renderKey);
}

function refreshSetLibrary(card) {
  const editor = card.querySelector(".raw-editor");
  if (!editor) return;
  const activeId = card.dataset.activeSavedSet || "";
  const matchingSaved = savedSets.find((entry) => entry.id === activeId && normalizedSetText(entry.text) === normalizedSetText(editor.value));
  const deleteButton = card.querySelector("[data-delete-set]");
  if (deleteButton) deleteButton.disabled = !matchingSaved;
}

function openSaveSetRow(card) {
  const row = card.querySelector("[data-save-set-row]");
  const input = card.querySelector("[data-save-set-name]");
  if (!row || !input) return;
  row.hidden = false;
  input.value = "";
  input.focus();
}

function closeSaveSetRow(card) {
  const row = card.querySelector("[data-save-set-row]");
  if (row) row.hidden = true;
}

function saveCurrentSet(card) {
  const input = card.querySelector("[data-save-set-name]");
  const editor = card.querySelector(".raw-editor");
  const name = input?.value.trim();
  if (!name || !editor) {
    input?.focus();
    return;
  }
  const pokemon = parseSet(editor.value).name;
  const id = `saved:${Date.now()}:${Math.random().toString(36).slice(2, 8)}`;
  savedSets.push({ id, name, pokemon, text: stripAbilityEnabled(editor.value), abilityEnabled: abilityEnabled(card.dataset.setCard) });
  persistSavedSets();
  card.dataset.activeSavedSet = id;
  closeSaveSetRow(card);
  document.querySelectorAll("[data-set-card]").forEach(refreshSetLibrary);
}

function deleteCurrentSavedSet(card) {
  const id = card.dataset.activeSavedSet;
  if (!id) return;
  savedSets = savedSets.filter((entry) => entry.id !== id);
  persistSavedSets();
  delete card.dataset.activeSavedSet;
  document.querySelectorAll("[data-set-card]").forEach(refreshSetLibrary);
}

function initMoves() {
  document.querySelector("[data-move-selector]")?.addEventListener("change", (event) => {
    addMoveToAttackerSet(event.target.value);
  });
  document.addEventListener("click", (event) => {
    const deleteButton = event.target.closest("[data-delete-move]");
    if (deleteButton) {
      deleteMoveFromAttackerSet(deleteButton.dataset.deleteMove);
      return;
    }
    const move = event.target.closest(".move");
    if (!move) return;
    if (event.target.closest(".crit-toggle")) {
      saveState();
      autoRun();
      return;
    }
    if (move.dataset.move) setSelectedMove(move.dataset.move);
    saveState();
    autoRun();
  });
}

function addMoveToAttackerSet(moveName) {
  if (!moveName) return;
  const card = document.querySelector('[data-set-card="attacker"]');
  const editor = card?.querySelector(".raw-editor");
  if (!card || !editor) return;
  const parsed = parseSet(editor.value);
  if (parsed.moves.includes(moveName)) {
    setSelectedMove(moveName);
    renderMoveSelector();
    return;
  }
  editor.value = `${editor.value.trimEnd()}\n- ${moveName}`;
  delete card.dataset.activeSavedSet;
  const moveInput = document.querySelector('[name="move_name"]');
  if (moveInput) moveInput.value = moveName;
  syncRawEditor(editor);
  refreshSetLibrary(card);
  saveState();
  autoRun();
}

function deleteMoveFromAttackerSet(moveName) {
  const card = document.querySelector('[data-set-card="attacker"]');
  const editor = card?.querySelector(".raw-editor");
  if (!card || !editor || !moveName) return;
  editor.value = editor.value
    .split(/\r?\n/)
    .filter((line) => !(line.trim().startsWith("-") && normalizeName(line.replace(/^-+\s*/, "")) === normalizeName(moveName)))
    .join("\n");
  delete card.dataset.activeSavedSet;
  const remainingMoves = parseSet(editor.value).moves;
  const moveInput = document.querySelector('[name="move_name"]');
  if (moveInput?.value === moveName || !remainingMoves.includes(moveInput?.value)) {
    if (moveInput) moveInput.value = remainingMoves[0] || "";
  }
  syncRawEditor(editor);
  refreshSetLibrary(card);
  saveState();
  autoRun();
}

function initPersistentInputs() {
  document.querySelectorAll('[name="attacker_hp_percent"], [name="hp_percent"], [name="max_ko_chance"], [name="min_ko_chance"], [name="limit"], [name="hit_goal"], [data-move-effect-count]').forEach((input) => {
    input.addEventListener("input", () => {
      saveState();
      autoRun();
    });
    input.addEventListener("change", () => {
      saveState();
      autoRun();
    });
  });
}

function initPokemonSelectors() {
  document.querySelectorAll("[data-pokemon-combobox]").forEach((combo) => {
    const cardKey = combo.dataset.pokemonCombobox;
    const input = combo.querySelector("[data-pokemon-selector]");
    const choice = combo.querySelector(".pokemon-choice");
    const menu = combo.querySelector("[data-pokemon-menu]");
    const optionsNode = combo.querySelector("[data-pokemon-options]");
    const renderOptions = (showAll = false) => renderPokemonOptions(input, optionsNode, showAll);
    renderOptions(true);
    choice?.addEventListener("click", () => {
      input.value = choice.querySelector("[data-pokemon-choice]")?.textContent?.trim() || input.value;
      renderOptions(true);
      openPokemonMenu(choice, menu, input);
    });
    input?.addEventListener("input", () => {
      renderOptions();
      openPokemonMenu(choice, menu, input, false);
    });
    input?.addEventListener("keydown", (event) => {
      const options = [...(optionsNode?.querySelectorAll("[data-pokemon-option]") || [])];
      const active = optionsNode?.querySelector(".is-active");
      const activeIndex = options.indexOf(active);
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setActivePokemonOption(options, Math.min(activeIndex + 1, options.length - 1));
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        setActivePokemonOption(options, Math.max(activeIndex - 1, 0));
      } else if (event.key === "Enter") {
        event.preventDefault();
        const best = active || options[0];
        if (best) {
          applyPokemonSelection(cardKey, best.dataset.pokemonName, best.dataset.setId);
          closePokemonMenu(choice, menu);
        }
      } else if (event.key === "Escape") {
        closePokemonMenu(choice, menu);
      }
    });
    menu?.addEventListener("mousedown", (event) => {
      const option = event.target.closest("[data-pokemon-option]");
      if (!option) return;
      event.preventDefault();
      applyPokemonSelection(cardKey, option.dataset.pokemonName, option.dataset.setId);
      closePokemonMenu(choice, menu);
    });
    document.addEventListener("mousedown", (event) => {
      if (!combo.contains(event.target)) closePokemonMenu(choice, menu);
    });
  });
}

function initFormSelectors() {
  document.querySelectorAll("[data-form-selector]").forEach((select) => {
    select.addEventListener("change", () => applyFormSelection(select.dataset.formSelector, select.value));
  });
}

function syncFormSelector(card, species) {
  const control = card.querySelector("[data-form-control]");
  const select = card.querySelector("[data-form-selector]");
  if (!control || !select || !speciesForms.size) return;
  const base = baseSpeciesName(species);
  const forms = speciesForms.get(base) || [];
  control.hidden = forms.length <= 1;
  if (forms.length <= 1) return;
  select.innerHTML = forms.map((form) => `<option value="${escapeAttr(form)}">${escapeHtml(formLabel(base, form))}</option>`).join("");
  const canonical = canonicalSpeciesName(species);
  select.value = forms.includes(canonical) ? canonical : defaultSpeciesForBase(base);
}

function formLabel(base, species) {
  if (normalizeName(base) === normalizeName(species)) return "Base Form";
  if (species.startsWith("Mega ")) {
    const suffix = species.slice(5 + base.length).trim();
    return suffix ? `Mega ${suffix}` : "Mega";
  }
  const detail = species.match(/\((.+)\)$/)?.[1];
  return detail || species;
}

function initItemSelectors() {
  document.querySelectorAll("[data-item-combobox]").forEach((combo) => {
    const cardKey = combo.dataset.itemCombobox;
    const input = combo.querySelector("[data-item-selector]");
    const choice = combo.querySelector(".item-choice");
    const menu = combo.querySelector("[data-item-menu]");
    const optionsNode = combo.querySelector("[data-item-options]");
    const renderOptions = (showAll = false) => renderItemOptions(input, optionsNode, showAll);
    renderOptions(true);
    choice?.addEventListener("click", () => {
      input.value = choice.querySelector("[data-item-choice]")?.textContent?.trim() || input.value;
      renderOptions(true);
      openPokemonMenu(choice, menu, input);
    });
    input?.addEventListener("input", () => {
      renderOptions();
      openPokemonMenu(choice, menu, input, false);
    });
    input?.addEventListener("keydown", (event) => {
      const options = [...(optionsNode?.querySelectorAll("[data-item-option]") || [])];
      const active = optionsNode?.querySelector(".is-active");
      const activeIndex = options.indexOf(active);
      if (event.key === "ArrowDown") {
        event.preventDefault();
        setActivePokemonOption(options, Math.min(activeIndex + 1, options.length - 1));
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        setActivePokemonOption(options, Math.max(activeIndex - 1, 0));
      } else if (event.key === "Enter") {
        event.preventDefault();
        const best = active?.dataset.itemName || options[0]?.dataset.itemName;
        if (best) {
          applyItemSelection(cardKey, best);
          closePokemonMenu(choice, menu);
        }
      } else if (event.key === "Escape") {
        closePokemonMenu(choice, menu);
      }
    });
    menu?.addEventListener("mousedown", (event) => {
      const option = event.target.closest("[data-item-option]");
      if (!option) return;
      event.preventDefault();
      applyItemSelection(cardKey, option.dataset.itemName);
      closePokemonMenu(choice, menu);
    });
    document.addEventListener("mousedown", (event) => {
      if (!combo.contains(event.target)) closePokemonMenu(choice, menu);
    });
  });
}

function renderPokemonOptions(input, optionsNode, showAll = false) {
  if (!input || !optionsNode) return;
  const matches = fuzzyPokemonMatches(showAll ? "" : input.value, 24);
  const renderKey = `pokemon:${matches.map(({ name, setId }) => `${name}:${setId || ""}`).join("\u0000")}`;
  if (optionsNode.dataset.renderKey === renderKey) return;
  optionsNode.dataset.renderKey = renderKey;
  optionsNode.innerHTML = matches.length
    ? matches.map(({ name, pokemon, setName, setId, saved }, index) => `<button class="pokemon-option ${setName ? "set-option" : "species-option"} ${saved ? "saved-option" : ""} ${index === 0 ? "is-active" : ""}" type="button" role="option" data-pokemon-option data-pokemon-name="${escapeAttr(pokemon || name)}"${setId ? ` data-set-id="${escapeAttr(setId)}"` : ""}>${setName ? `<span>${escapeHtml(setName)}</span>` : `<b>${escapeHtml(name)}</b>`}</button>`).join("")
    : `<div class="pokemon-option empty" role="option" aria-disabled="true">No match</div>`;
}

function renderItemOptions(input, optionsNode, showAll = false) {
  if (!input || !optionsNode) return;
  const matches = fuzzyItemMatches(showAll ? "" : input.value, 24);
  const renderKey = `item:${matches.map(({ name }) => name).join("\u0000")}`;
  if (optionsNode.dataset.renderKey === renderKey) return;
  optionsNode.dataset.renderKey = renderKey;
  optionsNode.innerHTML = matches.length
    ? matches.map(({ name }, index) => `<button class="pokemon-option ${index === 0 ? "is-active" : ""}" type="button" role="option" data-item-option data-item-name="${escapeAttr(name)}">${escapeHtml(name)}</button>`).join("")
    : `<div class="pokemon-option empty" role="option" aria-disabled="true">No match</div>`;
}

function openPokemonMenu(choice, menu, input, selectText = true) {
  if (!menu) return;
  choice?.setAttribute("aria-expanded", "true");
  menu.classList.add("open");
  if (input) {
    requestAnimationFrame(() => {
      input.focus();
      if (selectText) input.select();
    });
  }
}

function closePokemonMenu(choice, menu) {
  if (!menu) return;
  choice?.setAttribute("aria-expanded", "false");
  menu.classList.remove("open");
}

function setActivePokemonOption(options, index) {
  options.forEach((option, optionIndex) => {
    option.classList.toggle("is-active", optionIndex === index);
  });
  options[index]?.scrollIntoView({ block: "nearest" });
  scheduleSpeculation(options[index]);
}

function fuzzyPokemonMatches(query, limit) {
  const key = normalizeName(query);
  const speciesMatches = pokemonSearchList.filter((entry) => key && entry.key.includes(key));
  if (speciesMatches.length) {
    const species = new Set(speciesMatches.map((entry) => entry.name));
    return fuzzyMatches(pokemonOptionSearchList.filter((entry) => species.has(entry.pokemon)), query, limit);
  }
  // Fuzzy matching is useful for species, but long preset titles produce
  // unrelated subsequence matches. Search those titles by literal text only.
  const candidates = pokemonOptionSearchList.map((entry) => ({
    ...entry,
    key: key && entry.key.includes(key) ? entry.key : normalizeName(entry.pokemon),
  }));
  return fuzzyMatches(candidates, query, limit);
}

function fuzzyItemMatches(query, limit) {
  return fuzzyMatches(itemSearchList, query, limit);
}

function fuzzyMatches(entries, query, limit) {
  const normalizedQuery = normalizeName(query);
  if (!normalizedQuery) return entries.slice(0, limit).map((entry) => ({ ...entry, score: 0 }));
  const scored = entries.map((entry) => ({ ...entry, score: fuzzyScore(normalizedQuery, entry.key) }))
    .filter((entry) => entry.score !== null)
    .sort((a, b) => a.score - b.score || a.name.localeCompare(b.name));
  return scored.slice(0, limit);
}

function fuzzyScore(query, candidate) {
  if (!query) return 0;
  if (candidate === query) return -1000;
  if (candidate.startsWith(query)) return -500 + candidate.length - query.length;
  if (candidate.includes(query)) return -250 + candidate.indexOf(query);
  let last = -1;
  let score = 0;
  for (const char of query) {
    const index = candidate.indexOf(char, last + 1);
    if (index < 0) return null;
    score += index - last;
    last = index;
  }
  return score + candidate.length;
}

function applyPokemonSelection(cardKey, rawName, setId = "") {
  const card = document.querySelector(`[data-set-card="${cardKey}"]`);
  const editor = card?.querySelector(".raw-editor");
  if (!card || !editor) return;

  const selectedBase = pokemonList.find((name) => normalizeName(name) === normalizeName(rawName));
  if (!selectedBase) return;
  const selected = defaultSpeciesForBase(selectedBase);
  const previous = parseSet(editor.value).name;
  const selector = card.querySelector("[data-pokemon-selector]");
  const choice = card.querySelector("[data-pokemon-choice]");
  if (selector) selector.value = selectedBase;
  if (choice) choice.replaceChildren(document.createTextNode(selectedBase));
  if (setId && setId !== "blank") {
    const preset = [...builtInSets, ...savedSets].find((entry) => entry.id === setId);
    if (preset) {
      setChecked(`[data-set-card="${cardKey}"] [data-ability-toggle]`, preset.abilityEnabled ?? true);
      editor.value = setToMegaFormFromItem(preset.text);
      if (setId.startsWith("saved:")) card.dataset.activeSavedSet = setId;
      else delete card.dataset.activeSavedSet;
      syncRawEditor(editor);
      const label = `${selectedBase} (${setId.startsWith("saved:") ? "★ " : ""}${preset.name})`;
      if (selector) selector.value = label;
      if (choice) choice.replaceChildren(document.createTextNode(label));
      refreshSetLibrary(card);
      saveState();
      autoRun();
      return;
    }
  }
  if (setId === "blank") {
    setChecked(`[data-set-card="${cardKey}"] [data-ability-toggle]`, true);
    editor.value = buildBlankPokemonSet(card, selected);
    delete card.dataset.activeSavedSet;
    syncRawEditor(editor);
    refreshSetLibrary(card);
    saveState();
    autoRun();
    return;
  }
  if (normalizeName(previous) === normalizeName(selected)) return;
  setChecked(`[data-set-card="${cardKey}"] [data-ability-toggle]`, true);

  resetCardTraining(card);
  resetCardBoosts(card);
  clearCardMoves(card);
  const commonSet = setsForPokemon(selected).builtIn[0] || setsForPokemon(selectedBase).builtIn[0];
  let nextSet = commonSet?.text || buildBlankPokemonSet(card, selected);
  const megaStone = !commonSet && megaStoneForPokemon(selected);
  if (megaStone) nextSet = setFirstLineItem(nextSet, megaStone);
  editor.value = nextSet;
  delete card.dataset.activeSavedSet;
  syncRawEditor(editor);
  refreshSetLibrary(card);
  saveState();
  autoRun();
}

function applyFormSelection(cardKey, species) {
  const card = document.querySelector(`[data-set-card="${cardKey}"]`);
  const editor = card?.querySelector(".raw-editor");
  if (!card || !editor || !speciesList.includes(species)) return;
  let text = setFirstLineSpecies(editor.value, species);
  const megaStone = megaStoneForPokemon(species);
  const currentItem = parseSet(text).item;
  if (megaStone) text = setFirstLineItem(text, megaStone);
  else if (Object.hasOwn(megaStonePokemon, currentItem)) text = setFirstLineItem(text, "None");
  text = replaceOrInsertLine(text, /^Ability:/i, `Ability: ${primaryAbility(species) || "None"}`);
  editor.value = text;
  delete card.dataset.activeSavedSet;
  syncRawEditor(editor);
  refreshSetLibrary(card);
  saveState();
  autoRun();
}

function applyItemSelection(cardKey, rawName) {
  const card = document.querySelector(`[data-set-card="${cardKey}"]`);
  const editor = card?.querySelector(".raw-editor");
  if (!card || !editor) return;

  const selected = itemList.find((name) => normalizeName(name) === normalizeName(rawName));
  if (!selected) return;
  const selector = card.querySelector("[data-item-selector]");
  const choice = card.querySelector("[data-item-choice]");
  if (selector) selector.value = selected;
  if (choice) choice.replaceChildren(document.createTextNode(selected));

  editor.value = setFirstLineItem(editor.value, selected);
  delete card.dataset.activeSavedSet;
  syncRawEditor(editor);
  refreshSetLibrary(card);
  saveState();
  autoRun();
}

function setFirstLineItem(text, item) {
  const lines = text.split(/\r?\n/);
  const [rawName = "Unknown"] = (lines[0] || "Unknown").split("@").map((part) => part.trim());
  lines[0] = normalizeName(item) === "none" ? rawName : `${rawName} @ ${item}`;
  return lines.join("\n");
}

function setFirstLineSpecies(text, species) {
  const lines = text.split(/\r?\n/);
  const item = (lines[0] || "").split("@").slice(1).join("@").trim();
  lines[0] = item && normalizeName(item) !== "none" ? `${species} @ ${item}` : species;
  return lines.join("\n");
}

function megaStoneForPokemon(name) {
  const selectedKey = normalizeMegaPokemonKey(name);
  for (const [stone, pokemon] of Object.entries(megaStonePokemon)) {
    const matches = megaPokemonNameVariants(pokemon).some(
      (variant) => normalizeMegaPokemonKey(variant) === selectedKey,
    );
    if (matches) {
      return stone;
    }
  }
  return null;
}

function megaPokemonNameVariants(pokemon) {
  const variants = [pokemon];
  const splitMega = pokemon.match(/^Mega (.+) ([XYZ])$/);
  if (splitMega) variants.push(`${splitMega[1]}-Mega-${splitMega[2]}`);
  else if (pokemon.startsWith("Mega ")) variants.push(`${pokemon.slice(5)}-Mega`);
  return variants;
}

function normalizeMegaPokemonKey(name) {
  return normalizeName(name);
}

function buildBlankPokemonSet(card, name) {
  const ability = primaryAbility(name) || "None";
  const nature = card.querySelector("[data-card-nature]")?.value || "Hardy";
  const natureLine = nature && nature !== "Any" ? nature : "Hardy";
  return `${name}\nAbility: ${ability}\n${natureLine} Nature\nSPs: 0 HP`;
}

function resetCardTraining(card) {
  card.querySelectorAll("[data-sp-key]").forEach((input) => {
    input.value = "0";
  });
}

function resetCardBoosts(card) {
  card.querySelectorAll("[data-boost-key]").forEach((input) => {
    if (input.disabled) return;
    input.value = "0";
    delete input.dataset.auto;
    delete input.dataset.base;
  });
}

function clearCardMoves(card) {
  const moves = card.querySelector('[data-field="moves"]');
  if (moves) moves.innerHTML = `<div class="empty-moves">No moves selected</div>`;
  if (card.dataset.setCard === "attacker") {
    const moveInput = document.querySelector('[name="move_name"]');
    if (moveInput) moveInput.value = "";
  }
}

function initSwap() {
  document.querySelector(".swap-action")?.addEventListener("click", () => {
    const attacker = document.querySelector('[data-set-card="attacker"] .raw-editor');
    const defender = document.querySelector('[data-set-card="defender"] .raw-editor');
    if (!attacker || !defender) return;
    [attacker.value, defender.value] = [defender.value, attacker.value];
    const attackerToggle = attacker.closest("[data-set-card]").querySelector("[data-ability-toggle]");
    const defenderToggle = defender.closest("[data-set-card]").querySelector("[data-ability-toggle]");
    [attackerToggle.checked, defenderToggle.checked] = [defenderToggle.checked, attackerToggle.checked];
    const attackerHp = document.querySelector('[name="attacker_hp_percent"]');
    const defenderHp = document.querySelector('[name="hp_percent"]');
    if (attackerHp && defenderHp) [attackerHp.value, defenderHp.value] = [defenderHp.value, attackerHp.value];
    delete attacker.closest("[data-set-card]")?.dataset.activeSavedSet;
    delete defender.closest("[data-set-card]")?.dataset.activeSavedSet;
    syncRawEditor(attacker);
    syncRawEditor(defender);
    document.querySelectorAll("[data-set-card]").forEach(refreshSetLibrary);
    saveState();
    autoRun();
  });
}

function fieldPayload() {
  syncToggleLabels();
  const value = (name) => document.querySelector(`input[name="${name}"]:checked`)?.value || "None";
  const checked = (name) => document.querySelector(`input[name="${name}"]`)?.checked || false;
  const boostValue = (name) => {
    const parsed = Number(document.querySelector(`[name="${name}"]`)?.value || 0);
    return Number.isFinite(parsed) ? parsed : 0;
  };
  const boosts = (prefix) => ({
    attack: boostValue(`${prefix}_attack`),
    defense: boostValue(`${prefix}_defense`),
    special_attack: boostValue(`${prefix}_special_attack`),
    special_defense: boostValue(`${prefix}_special_defense`),
    speed: boostValue(`${prefix}_speed`),
  });
  return {
    format: value("format"), terrain: value("terrain"), weather: value("weather"),
    gravity: checked("gravity"), fairy_aura: checked("fairy_aura"), protect: checked("protect"),
    helping_hand: checked("helping_hand"), attacker_tailwind: false,
    defender_tailwind: false, defender_reflect: checked("defender_reflect"),
    defender_light_screen: checked("defender_light_screen"), defender_aurora_veil: checked("defender_aurora_veil") && value("weather") === "Snow",
    defender_friend_guard: checked("defender_friend_guard"), attacker_hp_percent: number("attacker_hp_percent", 100),
    attacker_boosts: boosts("attacker"), defender_boosts: boosts("defender"),
  };
}

function currentPayload() {
  const hitGoal = Math.max(1, Math.min(3, number("hit_goal", 1)));
  const base = {
    attacker_set: setWithStatus(normalizedSetText(document.querySelector('[name="attacker_set"]')?.value || ""), "attacker"),
    defender_set: setWithStatus(normalizedSetText(document.querySelector('[name="defender_set"]')?.value || ""), "defender"),
    attacker_ability_enabled: abilityEnabled("attacker"),
    defender_ability_enabled: abilityEnabled("defender"),
    move_name: document.querySelector('[name="move_name"]')?.value || "",
    move_times_affected: moveEffectCount("move_times_affected"),
    critical: selectedCrit(),
    field: fieldPayload(),
  };
  const path = location.pathname;
  if (path.includes("ko")) return { path: "/api/ko", body: { ...base, min_ko_chance: koChance("min_ko_chance", 16), nature: natureValue("attacker"), optimize_nature: optimizeNature("attacker"), limit: number("limit", 10) } };
  if (path.includes("optimize")) return { path: "/api/optimize/defensive", body: { benchmarks: [base], full_spend: false, locked: lockedStats(), limit: number("limit", 10) } };
  if (hitGoal > 1) {
    return {
      path: "/api/survive-sequence",
      body: {
        defender_set: base.defender_set,
        defender_ability_enabled: base.defender_ability_enabled,
        hits: Array.from({ length: hitGoal }, () => ({
          attacker_set: base.attacker_set,
          attacker_ability_enabled: base.attacker_ability_enabled,
          move_name: base.move_name,
          move_times_affected: base.move_times_affected,
          critical: base.critical,
          field: base.field,
        })),
        max_ko_chance: koChance("max_ko_chance", 2),
        hp_percent: number("hp_percent", 100),
        nature: natureValue("defender"),
        optimize_nature: optimizeNature("defender"),
        limit: number("limit", 10),
      },
    };
  }
  return { path: "/api/survive", body: { ...base, max_ko_chance: koChance("max_ko_chance", 2), hp_percent: number("hp_percent", 100), nature: natureValue("defender"), optimize_nature: optimizeNature("defender"), limit: number("limit", 10) } };
}

function lockedStats() {
  const read = (name) => {
    const value = document.querySelector(`[name="${name}"]`)?.value;
    return value === "" || value == null ? null : Number(value);
  };
  return { hp: read("lock_hp"), attack: read("lock_attack"), defense: read("lock_defense"), special_attack: read("lock_special_attack"), special_defense: read("lock_special_defense"), speed: read("lock_speed") };
}

function natureValue(cardKey) {
  const value = document.querySelector(`[data-set-card="${cardKey}"] [data-card-nature]`)?.value || "";
  return value && value !== "Any" ? value : null;
}

function optimizeNature(cardKey) {
  return document.querySelector(`[data-set-card="${cardKey}"] [data-card-nature]`)?.value === "Any";
}

function number(name, fallback) {
  return Number(document.querySelector(`[name="${name}"]`)?.value || fallback);
}

function moveEffectCount(name) {
  const value = Number(document.querySelector(`[name="${name}"]`)?.value || 0);
  if (!Number.isFinite(value)) return 0;
  return Math.max(0, Math.min(6, Math.round(value)));
}

function koChance(name, fallbackRolls) {
  const rolls = Number(document.querySelector(`[name="${name}"]`)?.value || fallbackRolls);
  return Math.max(0, Math.min(16, rolls)) / 16;
}

function cardTypes(cardKey) {
  return [...document.querySelectorAll(`[data-set-card="${cardKey}"] [data-field="types"] span`)]
    .map((span) => span.textContent.trim())
    .filter((type) => type && type !== "..." && type !== "Unknown");
}

function collectState() {
  const fieldInput = (selector) => document.querySelector(selector);
  return {
    attacker: stripAbilityEnabled(document.querySelector('[data-set-card="attacker"] .raw-editor')?.value || ""),
    defender: stripAbilityEnabled(document.querySelector('[data-set-card="defender"] .raw-editor')?.value || ""),
    attackerTypes: cardTypes("attacker"),
    defenderTypes: cardTypes("defender"),
    move: document.querySelector('[name="move_name"]')?.value || "",
    moveTimesAffected: document.querySelector('[name="move_times_affected"]')?.value || "0",
    attackerHpPercent: fieldInput('[name="attacker_hp_percent"]')?.value || "100",
    hpPercent: fieldInput('[name="hp_percent"]')?.value || "100",
    maxKo: fieldInput('[name="max_ko_chance"]')?.value || "2",
    minKo: fieldInput('[name="min_ko_chance"]')?.value || "16",
    hitGoal: fieldInput('[name="hit_goal"]')?.value || "1",
    limit: fieldInput('[name="limit"]')?.value || "10",
    attackerNature: fieldInput('[data-set-card="attacker"] [data-card-nature]')?.value || "",
    defenderNature: fieldInput('[data-set-card="defender"] [data-card-nature]')?.value || "",
    attackerAbilityOn: fieldInput('[data-set-card="attacker"] [data-ability-toggle]')?.checked ?? true,
    defenderAbilityOn: fieldInput('[data-set-card="defender"] [data-ability-toggle]')?.checked ?? true,
    attackerStatus: fieldInput('[data-set-card="attacker"] [data-status-select]')?.value || "Healthy",
    defenderStatus: fieldInput('[data-set-card="defender"] [data-status-select]')?.value || "Healthy",
    crits: Object.fromEntries([...document.querySelectorAll("[data-crit-move]")].map((input) => [input.dataset.critMove, input.checked])),
    boosts: Object.fromEntries([...document.querySelectorAll("[data-boost-key]")].map((input) => [input.name, input.value])),
    field: {
      format: document.querySelector('input[name="format"]:checked')?.value || "Doubles",
      terrain: document.querySelector('input[name="terrain"]:checked')?.value || "None",
      weather: document.querySelector('input[name="weather"]:checked')?.value || "None",
      checks: Object.fromEntries(["fairy_aura", "gravity", "protect", "helping_hand", "defender_aurora_veil", "defender_reflect", "defender_light_screen", "defender_friend_guard"].map((name) => [name, fieldInput(`[name="${name}"]`)?.checked || false])),
    },
  };
}

let saveStateTimer = null;

function saveStateNow() {
  try {
    localStorage.setItem(storageKey, JSON.stringify(collectState()));
  } catch (_) {}
}

function saveState() {
  clearTimeout(saveStateTimer);
  saveStateTimer = setTimeout(saveStateNow, 120);
}

function restoreState() {
  try {
    const state = JSON.parse(localStorage.getItem(storageKey) || "null");
    if (!state) return false;
    restoredState = state;
    setValue('[data-set-card="attacker"] .raw-editor', state.attacker);
    setValue('[data-set-card="defender"] .raw-editor', state.defender);
    setValue('[name="move_name"]', state.move);
    setValue('[name="move_times_affected"]', state.moveTimesAffected);
    setValue('[name="attacker_hp_percent"]', state.attackerHpPercent);
    setValue('[name="hp_percent"]', state.hpPercent);
    setValue('[name="max_ko_chance"]', normalizeKoRollValue(state.maxKo, 2));
    setValue('[name="min_ko_chance"]', normalizeKoRollValue(state.minKo, 16));
    setValue('[name="hit_goal"]', state.hitGoal);
    setValue('[name="limit"]', state.limit);
    setValue('[data-set-card="attacker"] [data-card-nature]', state.attackerNature);
    setValue('[data-set-card="defender"] [data-card-nature]', state.defenderNature);
    setChecked('[data-set-card="attacker"] [data-ability-toggle]', state.attackerAbilityOn);
    setChecked('[data-set-card="defender"] [data-ability-toggle]', state.defenderAbilityOn);
    for (const key of ["attacker", "defender"]) {
      const editor = document.querySelector(`[data-set-card="${key}"] .raw-editor`);
      if (editor && typeof state[`${key}AbilityOn`] === "boolean") {
        editor.value = stripAbilityEnabled(editor.value);
      }
    }
    setValue('[data-set-card="attacker"] [data-status-select]', state.attackerStatus);
    setValue('[data-set-card="defender"] [data-status-select]', state.defenderStatus);
    for (const [name, value] of Object.entries(state.boosts || {})) setValue(`[name="${cssEscape(name)}"]`, value);
    setRadio("format", state.field?.format);
    setRadio("terrain", state.field?.terrain);
    setRadio("weather", state.field?.weather);
    for (const [name, checked] of Object.entries(state.field?.checks || {})) setChecked(`[name="${cssEscape(name)}"]`, checked);
    for (const [move, checked] of Object.entries(state.crits || {})) setChecked(`[data-crit-move="${cssEscape(move)}"]`, checked);
    return true;
  } catch (_) {
    return false;
  }
}

function applyRestoredDynamicState() {
  const state = restoredState;
  if (!state) return;
  setValue('[data-set-card="attacker"] [data-status-select]', state.attackerStatus);
  setValue('[data-set-card="defender"] [data-status-select]', state.defenderStatus);
  for (const [move, checked] of Object.entries(state.crits || {})) setChecked(`[data-crit-move="${cssEscape(move)}"]`, checked);
  document.querySelectorAll("[data-status-select]").forEach((select) => {
    const card = select.closest("[data-set-card]");
    const editor = card?.querySelector(".raw-editor");
    if (card && editor) editor.value = setWithStatus(editor.value, card.dataset.setCard);
  });
  document.querySelectorAll(".raw-editor").forEach(syncRawEditor);
}

function setValue(selector, value) {
  if (value == null || value === "") return;
  const input = document.querySelector(selector);
  if (input) input.value = value;
}

function normalizeKoRollValue(value, fallbackRolls) {
  const parsed = Number(value);
  if (!Number.isFinite(parsed)) return String(fallbackRolls);
  if (parsed >= 0 && parsed <= 1 && !Number.isInteger(parsed)) return String(Math.round(parsed * 16));
  return String(Math.max(0, Math.min(16, Math.round(parsed))));
}

function setChecked(selector, checked) {
  const input = document.querySelector(selector);
  if (input && typeof checked === "boolean") input.checked = checked;
}

function setRadio(name, value) {
  if (!value) return;
  const input = document.querySelector(`input[name="${cssEscape(name)}"][value="${cssEscape(value)}"]`);
  if (input) input.checked = true;
}

function cssEscape(value) {
  return String(value).replace(/["\\]/g, "\\$&");
}

// Calculation scheduling: one active workflow per page (including the
// best-damage enrichment) plus at most one latest pending input. A newer input
// invalidates the running workflow's output but never aborts it to start
// another; once it settles the debounced latest input is submitted exactly
// once. This keeps a burst of edits from launching N server calculations.
const CALC_DEBOUNCE_MS = 320;

let activeWorkflow = null;    // { generation, controller } while a run is active
let workflowGeneration = 0;   // bumped on every input change to invalidate output
let debounceTimer = null;
let pendingRun = false;       // the latest valid input still needs a run
let debounceDue = false;      // the debounce window has elapsed for that input
// The ranked rows currently displayed. Apply actions map a row index back into
// this response array instead of trusting values echoed into the markup.
let currentResultContext = null; // { path, entries } while results are fresh

// Results loading skeleton. While a valid calculation is scheduled or running --
// including best-damage enrichment and work a newer edit has already superseded --
// the displayed markup stays in place but inert while an opaque skeleton covers
// it, so neither the old rows nor their Apply actions can be used. Only fresh
// results, an error, or the waiting state replace the panel.
const LOADING_LABEL = "Recalculating…";
const LOADING_ANNOUNCEMENT = "Recalculating results";

function resultsPanel() {
  return document.querySelector(".results-panel");
}

function markResultsStale() {
  resultsPanel()?.classList.add("is-stale");
}

// Any newer input makes the in-flight and displayed results obsolete.
function invalidateWorkflow() {
  workflowGeneration += 1;
  markResultsStale();
  invalidateApplyActions();
}

function rankingsPanel() {
  return document.querySelector("[data-rankings-panel]");
}

// Once inputs change the displayed rows no longer describe the current set, so
// their apply actions must be inert until fresh results arrive.
function invalidateApplyActions() {
  currentResultContext = null;
  for (const container of [resultsPanel(), rankingsPanel()]) {
    container?.querySelectorAll("[data-apply-index]").forEach((button) => {
      button.disabled = true;
      button.setAttribute("aria-disabled", "true");
    });
  }
}

function isLoadingCalculation() {
  return Boolean(activeWorkflow) || (pendingRun && canRunCalculation());
}

// A bounded preview keeps the summary legible even when the requested result
// count is large. Preserve the panel's existing geometry while work is pending.
function resultSkeletonMarkup() {
  const bar = (classes = "") => `<span class="skeleton-bar ${classes}" aria-hidden="true"></span>`;
  const stats = ["HP", "Atk", "Def", "SpA", "SpD", "Spe"]
    .map((label) => `<div class="skeleton-stat"><span>${label}</span>${bar("skeleton-value")}</div>`).join("");
  return `<div class="results-skeleton" data-results-skeleton aria-hidden="true">
  <div class="skeleton-head"><b>Live Verdict</b><span class="skeleton-status"><i></i>Calculating…</span></div>
  <div class="skeleton-hero-grid">
    <div class="skeleton-card skeleton-damage">
      <div class="skeleton-summary"><div>${bar("skeleton-caption")}${bar("skeleton-figure")}${bar("skeleton-percent")}</div><div>${bar("skeleton-caption")}${bar("skeleton-secondary")}</div><div>${bar("skeleton-caption")}${bar("skeleton-secondary")}</div></div>
      <div class="skeleton-meter-slot">${bar("skeleton-meter")}</div>
      <div class="skeleton-rolls-slot">${bar("skeleton-rolls")}</div>
    </div>
    <div class="skeleton-card skeleton-best">
      <div class="skeleton-spread-summary">${bar("skeleton-nature")}${bar("skeleton-spread")}</div>
      ${location.pathname.includes("ko") ? "" : `<div class="skeleton-target-slot">${bar("skeleton-target")}</div>`}
      <div class="skeleton-stats">${stats}</div>
    </div>
  </div>
</div>`;
}

// Align structural slots, never text fragments. Placeholders retain their own
// clean shapes while section starts, columns, and row spacing match the result.
function alignResultSkeleton(panel) {
  const skeleton = panel.querySelector("[data-results-skeleton]");
  if (!skeleton || !panel.querySelector(".damage-card")) return;
  skeleton.classList.add("skeleton-matched");
  const place = (source, target, parent = skeleton) => {
    const content = panel.querySelector(source);
    const slot = skeleton.querySelector(target);
    if (!slot) return;
    slot.hidden = !content || content.getBoundingClientRect().height === 0;
    if (slot.hidden) return;
    const box = content.getBoundingClientRect();
    const origin = parent.getBoundingClientRect();
    Object.assign(slot.style, {
      position: "absolute", left: `${box.left - origin.left}px`,
      top: `${box.top - origin.top}px`, width: `${box.width}px`, height: `${box.height}px`,
    });
  };
  for (const [source, target] of [
    [".results-head", ".skeleton-head"],
    [".damage-card", ".skeleton-damage"],
    [".best-card:not(.empty-state):not(.error-card)", ".skeleton-best"],
  ]) place(source, target);
  const damage = skeleton.querySelector(".skeleton-damage");
  for (const [source, target] of [
    [".damage-grid", ".skeleton-summary"],
    [".meter", ".skeleton-meter-slot"], [".damage-rolls summary", ".skeleton-rolls-slot"],
  ]) place(`.damage-card ${source}`, target, damage);
  const best = skeleton.querySelector(".skeleton-best");
  for (const [source, target] of [
    [".spread-summary", ".skeleton-spread-summary"], [".target-hp", ".skeleton-target-slot"],
    [".final-stats", ".skeleton-stats"],
  ]) place(`.best-card ${source}`, target, best);
}

let resultSkeletonObserver;

function resultsLoadingStatus() {
  let node = document.querySelector("[data-results-announcer]");
  if (node) return node;
  node = document.createElement("p");
  node.className = "sr-only";
  node.setAttribute("data-results-announcer", "");
  node.setAttribute("role", "status");
  resultsPanel()?.insertAdjacentElement("afterend", node);
  return node;
}

// The covered rows are inert, so the busy panel stays silent; the single polite
// announcement for a loading episode comes from this status region instead.
function announceResultsLoading() {
  const node = resultsLoadingStatus();
  if (node && node.textContent !== LOADING_ANNOUNCEMENT) node.textContent = LOADING_ANNOUNCEMENT;
}

function clearResultsLoadingAnnouncement() {
  const node = document.querySelector("[data-results-announcer]");
  if (node?.textContent) node.textContent = "";
}

function coverStaleResults(panel) {
  [...panel.children].forEach((node) => {
    if (node.hasAttribute("data-results-skeleton")) return;
    node.inert = true;
    node.setAttribute("aria-hidden", "true");
    node.setAttribute("data-skeleton-covered", "");
  });
}

function uncoverStaleResults(panel) {
  panel.querySelectorAll("[data-skeleton-covered]").forEach((node) => {
    node.inert = false;
    node.removeAttribute("aria-hidden");
    node.removeAttribute("data-skeleton-covered");
  });
}

function showLoadingSkeleton() {
  const panel = resultsPanel();
  if (!panel) return;
  if (!panel.querySelector("[data-results-skeleton]")) {
    coverStaleResults(panel);
    panel.insertAdjacentHTML("beforeend", resultSkeletonMarkup());
    alignResultSkeleton(panel);
    resultSkeletonObserver = new ResizeObserver(() => alignResultSkeleton(panel));
    resultSkeletonObserver.observe(panel);
  }
  panel.classList.add("loading");
  panel.setAttribute("aria-busy", "true");
  const mobileResult = document.querySelector("[data-mobile-result]");
  if (mobileResult) mobileResult.textContent = LOADING_LABEL;
  announceResultsLoading();
}

function hideLoadingSkeleton() {
  const panel = resultsPanel();
  if (!panel) return;
  resultSkeletonObserver?.disconnect();
  resultSkeletonObserver = null;
  panel.querySelector("[data-results-skeleton]")?.remove();
  uncoverStaleResults(panel);
  panel.classList.remove("loading");
  panel.setAttribute("aria-busy", "false");
  clearResultsLoadingAnnouncement();
}

// Loading is derived from the scheduler rather than from one fetch: it starts
// with a valid schedule and lasts through the debounce window, any superseded
// run, and the best-damage enrichment of the run that owns the current input.
function syncLoadingSkeleton() {
  if (isLoadingCalculation()) showLoadingSkeleton();
  else hideLoadingSkeleton();
}

function showWaitingResults() {
  const panel = resultsPanel();
  if (!panel) return;
  hideLoadingSkeleton();
  panel.classList.remove("is-stale");
  invalidateApplyActions();
  const mobileResult = document.querySelector("[data-mobile-result]");
  if (mobileResult) mobileResult.textContent = "Waiting";
  panel.innerHTML = `<div class="results-head"><b>Results</b></div><article class="best-card empty-state"><h2>Add a move</h2><p>Choose a move from the selector to calculate.</p></article>`;
  const rankings = rankingsPanel();
  if (rankings) {
    rankings.innerHTML = "";
    rankings.hidden = true;
  }
}

function startWorkflow() {
  const panel = resultsPanel();
  const rankings = rankingsPanel();
  const mobileResult = document.querySelector("[data-mobile-result]");
  const generation = workflowGeneration;
  const controller = new AbortController();
  const workflow = { generation, controller };
  activeWorkflow = workflow;
  syncLoadingSkeleton();

  (async () => {
    try {
      const { path, body } = currentPayload();
      const response = await fetch(path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body), signal: controller.signal });
      if (workflow.generation !== workflowGeneration) return;
      const data = await response.json();
      if (!response.ok) throw new Error(data.error || response.statusText);
      if (workflow.generation !== workflowGeneration) return;
      await attachBestDamageRolls(data, path, body, controller.signal);
      if (workflow.generation !== workflowGeneration) return;
      const rollsOpen = panel.querySelector(".damage-rolls")?.open || false;
      panel.innerHTML = renderResults(data);
      if (rankings) {
        const tableHtml = renderRankings(data);
        rankings.innerHTML = tableHtml;
        rankings.hidden = !tableHtml;
      }
      const rolls = panel.querySelector(".damage-rolls");
      if (rolls) rolls.open = rollsOpen;
      currentResultContext = rankedResultContext(path, data);
      updateResultPresentation(data);
      panel.classList.remove("is-stale");
      rankings?.classList.remove("is-stale");
      bindShareButton();
    } catch (error) {
      if (error.name === "AbortError") return;
      // A superseded run must never overwrite newer results or preview.
      if (workflow.generation !== workflowGeneration) return;
      if (mobileResult) mobileResult.textContent = "Calculation failed";
      invalidateApplyActions();
      panel.classList.remove("is-stale");
      panel.innerHTML = `<div class="results-head"><b>Results</b></div><article class="best-card error-card"><h2>Run failed</h2><p>${escapeHtml(error.message)}</p></article>`;
      if (rankings) {
        rankings.innerHTML = "";
        rankings.hidden = true;
      }
    } finally {
      if (activeWorkflow === workflow) {
        activeWorkflow = null;
        // The skeleton outlives this request whenever a newer input is still
        // waiting for its debounce, so a superseded run cannot reveal old rows.
        syncLoadingSkeleton();
      }
      // Drain the latest pending input once the active workflow is gone.
      if (pendingRun && debounceDue && !activeWorkflow) flushPendingRun();
    }
  })();
}

function flushPendingRun() {
  clearTimeout(debounceTimer);
  debounceTimer = null;
  if (!pendingRun || !debounceDue) return;
  // Never overlap workflows; the settling workflow drains this instead.
  if (activeWorkflow) return;
  if (!canRunCalculation()) {
    pendingRun = false;
    debounceDue = false;
    syncLoadingSkeleton();
    return;
  }
  pendingRun = false;
  debounceDue = false;
  startWorkflow();
}

function scheduleRun(due) {
  clearTimeout(debounceTimer);
  debounceTimer = null;
  if (!canRunCalculation()) {
    invalidateWorkflow();
    // Keep any obsolete workflow in its slot until it settles; do not abort the
    // client fetch, or a restored valid input could submit before the server job
    // finishes and lose automatic recovery to a 503.
    pendingRun = false;
    debounceDue = false;
    showWaitingResults();
    return;
  }
  invalidateWorkflow();
  pendingRun = true;
  debounceDue = due;
  // Show the skeleton as soon as a valid input is scheduled, so a pending
  // replacement stays covered through its own debounce window.
  syncLoadingSkeleton();
  if (due) {
    flushPendingRun();
    return;
  }
  debounceTimer = setTimeout(() => {
    debounceTimer = null;
    debounceDue = true;
    flushPendingRun();
  }, CALC_DEBOUNCE_MS);
}

function initRun() {
  document.querySelector("form.workspace")?.addEventListener("submit", (event) => {
    event.preventDefault();
    scheduleRun(true);
  });
}

async function attachBestDamageRolls(data, path, body, signal) {
  if (data.summary || signal.aborted) return;
  const matches = Array.isArray(data) ? data : (data.matches || []);
  const best = data.best || matches[0];
  if (!best) return;
  const damageBody = bestDamagePayload(path, body, best);
  if (!damageBody) return;
  try {
    const response = await fetch("/api/damage", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(damageBody),
      signal,
    });
    if (!response.ok) return;
    const damage = await response.json();
    if (Array.isArray(damage.rolls)) best.rolls = damage.rolls;
  } catch (error) {
    if (error.name === "AbortError") throw error;
  }
}

function bestDamagePayload(path, body, best) {
  let benchmark;
  let optimizedSide;
  if (path === "/api/survive" || path === "/api/ko") {
    benchmark = { ...body };
    optimizedSide = path === "/api/ko" ? "attacker_set" : "defender_set";
  } else if (path === "/api/survive-sequence") {
    const hit = body.hits?.[0];
    if (!hit) return null;
    benchmark = { ...hit, defender_set: body.defender_set, defender_ability_enabled: body.defender_ability_enabled };
    optimizedSide = "defender_set";
  } else if (path === "/api/optimize/defensive") {
    benchmark = { ...(body.benchmarks?.[0] || {}) };
    optimizedSide = "defender_set";
  } else {
    return null;
  }
  if (!benchmark[optimizedSide]) return null;
  benchmark[optimizedSide] = setWithOptimizedSpread(benchmark[optimizedSide], best);
  return {
    attacker_set: benchmark.attacker_set,
    defender_set: benchmark.defender_set,
    attacker_ability_enabled: benchmark.attacker_ability_enabled,
    defender_ability_enabled: benchmark.defender_ability_enabled,
    move_name: benchmark.move_name,
    move_times_affected: benchmark.move_times_affected || 0,
    critical: benchmark.critical || false,
    field: benchmark.field,
  };
}

function setWithOptimizedSpread(text, best) {
  let updated = text;
  if (best.sp_line) updated = replaceOrInsertLine(updated, /^(SPs|EVs):/i, best.sp_line);
  if (best.nature) updated = replaceOrInsertLine(updated, / Nature$/i, `${best.nature} Nature`);
  return updated;
}

function canRunCalculation() {
  return Boolean(
    document.querySelector('[name="move_name"]')?.value &&
    document.querySelector('[name="attacker_set"]')?.value &&
    document.querySelector('[name="defender_set"]')?.value
  );
}

let lastResultData = null;

function renderResults(data) {
  lastResultData = data;
  if (data.summary) {
    return resultShell(`${warningsCard(data.warnings)}<div class="hero-grid">${damageCard(data.summary, data.rolls)}</div>`, true, false);
  }
  const matches = Array.isArray(data) ? data : (data.matches || []);
  const best = data.best || matches[0] || null;
  const body = best
    ? `${warningsCard(data.warnings)}<div class="hero-grid">${damageCard(best.result || best.combined || {}, best.rolls)}${bestCard(best)}</div>`
    : `${warningsCard(data.warnings)}<article class="best-card empty-state"><h2>No matching spread</h2><p>No spread meets this target. Adjust the KO chance, nature, or battle conditions.</p></article>`;
  return resultShell(body, Boolean(best), Boolean(best && matches.length));
}

function renderRankings(data) {
  if (data.summary) return "";
  const matches = Array.isArray(data) ? data : (data.matches || []);
  return matches.length ? matchesTable(matches) : "";
}

function warningsCard(warnings) {
  if (!Array.isArray(warnings) || !warnings.length) return "";
  return `<article class="warning-card">${warnings.map((warning) => `<p>${escapeHtml(warning)}</p>`).join("")}</article>`;
}

function resultShell(body, hasResult = false, hasBestApply = false) {
  const disabled = hasResult ? "" : ' disabled aria-disabled="true"';
  const applyBest = hasBestApply
    ? `<button class="apply-best-action" type="button" data-apply-index="0">Apply #1</button>`
    : "";
  return `<div class="results-head"><b>Live Verdict</b><div class="result-actions">${applyBest}<button class="copy-set-action" type="button"${disabled}>Copy Set</button><button class="download-json-action" type="button"${disabled}>JSON</button><button class="share-action" type="button"${disabled}>Share</button></div></div>
${body}`;
}

function spreadSummary(line) {
  return String(line || "–").replace(/^SPs:\s*/i, "");
}

function bestCard(best) {
  const stats = best.final_stats || {};
  return `<article class="best-card" data-tab-panel="best" aria-label="Optimized spread"><div class="spread-summary"><b>${escapeHtml(best.nature || "–")}</b><span>${escapeHtml(spreadSummary(best.sp_line))}</span><small>${best.total_points ?? "–"} / 66 SP used</small></div><div class="target-stats">${location.pathname.includes("ko") ? "" : `<p class="target-hp">Target HP: <b>${stats.hp ?? "–"}</b></p>`}${finalStats(stats)}</div></article>`;
}

function damageCard(summary, rolls = summary.rolls || []) {
  const pmax = Math.max(0, Math.min(100, Number(summary.percent_max || 0)));
  const pmin = Math.max(0, Math.min(100, Number(summary.percent_min || 0)));
  const ko = Number(summary.ko_chance || 0);
  const tone = pmax >= 85 || ko >= 0.5 ? "is-lethal" : (pmax >= 50 || ko > 0 ? "is-warn" : "is-safe");
  const damageRolls = Array.isArray(rolls) && rolls.length
    ? `<details class="damage-rolls"><summary>${rolls.length} damage rolls</summary><code>${rolls.map((roll) => escapeHtml(roll)).join(", ")}</code></details>`
    : "";
  return `<article class="damage-card" data-tab-panel="damage"><div class="damage-grid"><div><small>Damage</small><b>${summary.min_damage ?? "–"}–${summary.max_damage ?? "–"} <span class="unit">HP</span></b><span>${fmt(summary.percent_min)}–${fmt(summary.percent_max)}%</span></div><div><small>KO chance</small><b class="ko-metric ${tone}">${percent(summary.ko_chance)}</b></div><div><small>Max damage</small><b>${summary.max_damage ?? "–"} HP</b></div></div><div class="meter ${tone}" aria-hidden="true"><span style="width: ${pmax}%"></span><span class="damage-range" style="left: ${pmin}%; width: ${Math.max(0, pmax - pmin)}%"></span></div>${damageRolls}</article>`;
}

function rankedEntries(data) {
  return Array.isArray(data) ? data : (data.matches || []);
}

// Damage summaries carry no ranked rows, so they expose no apply actions.
function rankedResultContext(path, data) {
  if (data.summary) return null;
  const entries = rankedEntries(data);
  return entries.length ? { path, entries } : null;
}

function matchesTable(matches) {
  const rows = matches.map((entry, index) => {
    const rank = entry.rank ?? index + 1;
    const nature = entry.nature || "–";
    const total = entry.total_points ?? "–";
    const result = entry.result || entry.combined || {};
    const label = `Apply spread rank ${rank}: ${nature}, ${spreadSummary(entry.sp_line)}`;
    return `<tr class="${index === 0 ? "best-row" : ""}"><td>#${rank}${index === 0 ? '<span class="sr-only"> (best)</span>' : ''}</td><td>${escapeHtml(nature)}</td><td>${escapeHtml(spreadSummary(entry.sp_line))}</td><td>${total} SP</td><td>${percent(result.ko_chance)}</td><td>${result.min_damage ?? "–"}–${result.max_damage ?? "–"}</td><td class="apply-col"><button type="button" class="apply-spread" data-apply-index="${index}" aria-label="${escapeAttr(label)}" title="Apply spread">Apply</button></td></tr>`;
  }).join("");
  return `<article class="table-card" data-tab-panel="all"><div class="table-head"><h2>Ranked Spreads</h2><span>${matches.length} results</span></div><div class="table-scroll" tabindex="0" role="region" aria-label="Ranked optimizer results"><table><thead><tr><th scope="col">Rank</th><th scope="col">Nature</th><th scope="col">SPs</th><th scope="col">Used</th><th scope="col">KO chance</th><th scope="col">Damage</th><th scope="col" class="apply-col">Action</th></tr></thead><tbody>${rows}</tbody></table></div></article>`;
}

function updateResultPresentation(data) {
  const matches = rankedEntries(data);
  const best = data.best || matches[0];
  const summary = data.summary || best?.result || best?.combined;
  const mobile = document.querySelector("[data-mobile-result]");
  if (mobile) mobile.textContent = summary ? `${summary.min_damage ?? "–"}–${summary.max_damage ?? "–"} HP · ${percent(summary.ko_chance)} KO` : "No matching spread";
}

// Survival, sequence and defensive-optimization rows describe the defender;
// KO (offensive) rows describe the attacker.
function applyTargetCardKey(path) {
  return path === "/api/ko" || path === "/api/optimize/offensive" ? "attacker" : "defender";
}

function fullSpsLine(sps) {
  return `SPs: ${statOrder.map(([key, label]) => `${Number(sps[key] || 0)} ${label}`).join(" / ")}`;
}

function applySpreadRow(path, entry) {
  const card = document.querySelector(`[data-set-card="${applyTargetCardKey(path)}"]`);
  const editor = card?.querySelector(".raw-editor");
  if (!card || !editor) return;
  const sps = parseSet(`Applied\n${entry.sp_line || ""}`).sps;
  let text = replaceOrInsertLine(editor.value, /^(SPs|EVs):/i, fullSpsLine(sps));
  const nature = entry.nature;
  const select = card.querySelector("[data-card-nature]");
  if (nature && nature !== "Any" && select && [...select.options].some((option) => option.value === nature)) {
    select.value = nature;
    text = replaceOrInsertLine(text, / Nature$/i, `${nature} Nature`);
  }
  editor.value = text;
  delete card.dataset.activeSavedSet;
  syncRawEditor(editor);
  refreshSetLibrary(card);
  saveState();
  autoRun();
}

function initApplyActions() {
  const handle = (event) => {
    const button = event.target.closest("[data-apply-index]");
    if (!button || button.disabled) return;
    const context = currentResultContext;
    const index = Number(button.dataset.applyIndex);
    if (!context || !Number.isInteger(index)) return;
    const entry = context.entries[index];
    if (!entry) return;
    applySpreadRow(context.path, entry);
  };
  resultsPanel()?.addEventListener("click", handle);
  rankingsPanel()?.addEventListener("click", handle);
}

function activeAbilityTerrain(parsed, enabled = parsed.abilityEnabled ?? true) {
  if (!enabled) return "";
  return {
    electricsurge: "Electric",
    grassysurge: "Grassy",
    mistysurge: "Misty",
    psychicsurge: "Psychic",
    hadronengine: "Electric",
    seedsower: "Grassy",
  }[normalizeName(parsed.ability)] || "";
}

function syncAbilityTerrain(card, parsed) {
  const terrain = activeAbilityTerrain(parsed, abilityEnabled(card.dataset.setCard));
  const previous = card.dataset.abilityTerrain || "";
  card.dataset.abilityTerrain = terrain;
  if (terrain === previous) return;
  if (terrain) {
    setRadio("terrain", terrain);
  } else if (document.querySelector('input[name="terrain"]:checked')?.value === previous) {
    const other = [...document.querySelectorAll("[data-set-card]")].find(peer => peer !== card);
    const otherSet = other?.querySelector(".raw-editor")?.value || "";
    setRadio("terrain", activeAbilityTerrain(parseSet(otherSet), abilityEnabled(other?.dataset.setCard)) || "None");
  }
  syncToggleLabels();
}

function syncAbilitySelector(card, parsed) {
  const select = card.querySelector("[data-ability-select]");
  if (!select) return;
  const available = speciesAbilities[normalizeName(parsed.name)] || speciesAbilities[normalizeName(megaAlias(parsed.name))] || [];
  const names = [...new Set([...available, parsed.ability].filter(Boolean))];
  select.innerHTML = names.map(name => `<option value="${escapeAttr(name)}">${escapeHtml(name)}</option>`).join("");
  select.value = parsed.ability;
}

function initAppShell() {
  document.querySelectorAll("[data-ability-select]").forEach(select => {
    select.addEventListener("change", () => {
      const card = select.closest("[data-set-card]");
      const editor = card.querySelector(".raw-editor");
      editor.value = replaceOrInsertLine(editor.value, /^Ability:/i, `Ability: ${select.value}`);
      delete card.dataset.activeSavedSet;
      syncRawEditor(editor);
      refreshSetLibrary(card);
      saveState();
      autoRun();
    });
  });
  const applyTheme = (theme) => {
    const valid = ["midnight", "slate", "light"].includes(theme) ? theme : "midnight";
    document.documentElement.dataset.theme = valid;
    if (valid !== "light") {
      try { localStorage.setItem("spreadlab.darkTheme", valid); } catch (_) {}
    }
    try { localStorage.setItem("spreadlab.theme", valid); } catch (_) {}
    const toggle = document.querySelector("[data-toggle-theme]");
    if (toggle) {
      const isLight = valid === "light";
      toggle.setAttribute("aria-label", isLight ? "Switch to dark theme" : "Switch to light theme");
      toggle.setAttribute("title", isLight ? "Switch to dark theme" : "Switch to light theme");
      toggle.innerHTML = isLight
        ? '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79Z"/></svg>'
        : '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>';
    }
  };
  try { applyTheme(localStorage.getItem("spreadlab.theme") || "midnight"); } catch (_) { applyTheme("midnight"); }
  document.querySelector("[data-toggle-theme]")?.addEventListener("click", () => {
    const current = document.documentElement.dataset.theme || "midnight";
    let dark = "midnight";
    try { dark = localStorage.getItem("spreadlab.darkTheme") || "midnight"; } catch (_) {}
    applyTheme(current === "light" ? dark : "light");
  });
  const dialog = document.querySelector("#shell-dialog");
  document.querySelectorAll("[data-open-dialog]").forEach(button => button.addEventListener("click", () => {
    const kind = button.dataset.openDialog;
    const title = dialog.querySelector("h2");
    const content = dialog.querySelector("[data-dialog-content]");
    if (kind === "settings") {
      title.textContent = "Display settings";
      content.innerHTML = `<label>Color theme<select data-theme-picker><option value="midnight">Midnight (Dark)</option><option value="slate">Slate (Dark)</option><option value="light">Daylight (Light)</option></select></label><p class="dialog-hint">Saved on this device.</p>`;
      const picker = content.querySelector("select");
      picker.value = document.documentElement.dataset.theme || "midnight";
      picker.addEventListener("change", () => applyTheme(picker.value));
    } else if (kind === "guides") {
      title.textContent = "Calculator guide";
      content.innerHTML = `<div class="guide-copy"><h3>Build a matchup</h3><p>Choose Pokémon or a preset from each selector. Paste / edit set accepts Showdown text. Pick an attacking move and set its critical-hit toggle when needed.</p><h3>Find a spread</h3><p>Defensive mode minimizes investment while staying below your KO chance limit. Offensive mode finds the investment needed to reach your minimum KO chance. Nature “Any” lets the optimizer choose. Ranked rows stay advisory until you hover, focus, or tap a row and choose Apply spread, which copies that row's SPs and nature onto the matching set.</p><h3>Read the result</h3><p>Damage shows the HP range for the selected matchup. For 2HKO or 3HKO targets, the summary evaluates the combined sequence. Expand damage rolls to inspect individual rolls. The SPs under each set show its current investment, so results never overwrite the set on their own.</p><h3>Battle state</h3><p>Active abilities can set terrain, weather, and boosts. Review conditions after changing Pokémon. All changes recalculate automatically.</p></div>`;
    } else {
      title.textContent = kind === "saved" ? "Saved sets" : "Metagame presets";
      const allSets = kind === "saved" ? savedSets : builtInSets;
      const hasCommon = allSets.some(set => set.id.startsWith("common:"));
      let sets = allSets;
      const snapshot = typeof COMMON_SETS === "object" ? COMMON_SETS : null;
      content.innerHTML = `<p class="dialog-hint" data-library-hint></p><div class="library-filters">${hasCommon ? '<label>Show<select data-library-source><option value="current">Regulation M-D presets</option><option value="common">Historical MB usage · Aug 2026</option><option value="all">All presets</option></select></label>' : ''}<label>Search<input data-library-search type="search" placeholder="Pokémon or set name"/></label><label>Load into<select data-library-side><option value="attacker">Attacker</option><option value="defender">Defender</option></select></label></div><div class="library-list" data-library-list></div>`;
      const render = () => {
        const source = content.querySelector("[data-library-source]")?.value;
        sets = source === "common" ? allSets.filter(set => set.id.startsWith("common:"))
          : source === "current" ? allSets.filter(set => set.id.startsWith("gen10:")) : allSets;
        content.querySelector("[data-library-hint]").textContent = kind === "saved" ? "Your sets saved on this device."
          : source === "common" ? `Historical Smogon ${snapshot.month} · Regulation ${snapshot.regulation} · ${snapshot.rating} rating · BO3. These rankings predate M-C/M-D additions.`
          : source === "current" ? "Regulation M-D competitive presets (includes Reg M-C and Reg M-D additions and Mega forms). Curated builds, not usage rankings."
          : "Current M-D presets and historical MB usage samples. Each usage sample identifies its original regulation and month.";
        const query = normalizeName(content.querySelector("[data-library-search]").value);
        const matches = sets.filter(set => normalizeName(`${set.pokemon} ${set.name}`).includes(query));
        content.querySelector("[data-library-list]").innerHTML = matches.length ? matches.map(set => `<button type="button" data-library-set="${escapeAttr(set.id)}"><b>${escapeHtml(set.pokemon)}</b><span>${escapeHtml(set.name)}</span></button>`).join("") : `<p class="dialog-hint">${kind === "saved" && !sets.length ? "No saved sets yet. Use Save set below either Pokémon." : "No matching sets."}</p>`;
      };
      content.querySelector("[data-library-search]").addEventListener("input", render);
      content.querySelector("[data-library-source]")?.addEventListener("change", render);
      content.querySelector("[data-library-list]").addEventListener("click", event => {
        const button = event.target.closest("[data-library-set]");
        const set = sets.find(set => set.id === button?.dataset.librarySet);
        if (!set) return;
        const side = content.querySelector("[data-library-side]").value;
        applyPokemonSelection(side, baseSpeciesName(canonicalSpeciesName(set.pokemon)), set.id);
        dialog.close();
        document.querySelector(`[data-set-card="${side}"] .pokemon-choice`)?.focus();
      });
      render();
    }
    dialog.showModal();
  }));
  dialog.querySelector("[data-close-dialog]").addEventListener("click", () => dialog.close());
}

function syncStatPresentation() {
  document.querySelectorAll("[data-sp-key]").forEach((input) => {
    const value = Math.max(0, Math.min(32, Number(input.value) || 0));
    input.classList.toggle("is-modified", value !== 0);
    const row = input.closest("[data-stat-row]");
    const slider = row?.querySelector("[data-sp-slider]");
    if (slider) {
      slider.value = String(value);
      slider.style.setProperty("--pct", `${(value / 32) * 100}%`);
    }
    const maxBtn = row?.querySelector("[data-sp-max]");
    if (maxBtn) maxBtn.classList.toggle("is-max", value >= 32);
  });
  document.querySelectorAll("[data-preview-sp]").forEach((cell) => {
    const value = Math.max(0, Math.min(32, Number(cell.textContent) || 0));
    const bar = cell.closest("[data-stat-row]")?.querySelector("[data-preview-bar]");
    if (bar) bar.style.width = `${(value / 32) * 100}%`;
  });
  document.querySelectorAll("[data-boost-key]").forEach((input) => {
    const val = Number(input.value) || 0;
    input.classList.toggle("is-modified", val !== 0);
    input.classList.toggle("is-boost-up", val > 0);
    input.classList.toggle("is-boost-down", val < 0);
  });
  document.querySelectorAll("[data-set-card]").forEach((card) => {
    const badge = card.querySelector("[data-sp-budget]");
    if (!badge) return;
    const inputs = [...card.querySelectorAll("[data-sp-key]")];
    const previews = [...card.querySelectorAll("[data-preview-sp]")];
    const total = inputs.length
      ? inputs.reduce((sum, node) => sum + (Number(node.value) || 0), 0)
      : previews.reduce((sum, node) => sum + (Number(node.textContent) || 0), 0);
    badge.hidden = false;
    badge.textContent = `${total}/66`;
    badge.classList.toggle("is-full", total === 66);
    badge.classList.toggle("is-over", total > 66);
  });
}

function finalStats(stats) {
  const map = [["HP", "hp"], ["Atk", "attack"], ["Def", "defense"], ["SpA", "special_attack"], ["SpD", "special_defense"], ["Spe", "speed"]];
  return `<div class="final-stats">${map.map(([label, key]) => `<span>${label}<b>${stats[key] ?? "-"}</b></span>`).join("")}</div>`;
}

function fmt(value) {
  return Number(value || 0).toFixed(1);
}

function percent(value) {
  return typeof value === "number" ? `${(value * 100).toFixed(1)}%` : "-";
}

function bindShareButton() {
  const flash = (node, label) => {
    const original = node.textContent;
    node.textContent = label;
    setTimeout(() => { if (node.isConnected) node.textContent = original; }, 1400);
  };
  const button = document.querySelector(".share-action");
  if (button && !button.dataset.shareBound) {
    button.dataset.shareBound = "true";
    button.addEventListener("click", async () => {
      const payload = {
        a: stripAbilityEnabled(document.querySelector('[name="attacker_set"]')?.value || ""),
        d: stripAbilityEnabled(document.querySelector('[name="defender_set"]')?.value || ""),
        attackerAbilityEnabled: abilityEnabled("attacker"),
        defenderAbilityEnabled: abilityEnabled("defender"),
        m: document.querySelector('[name="move_name"]')?.value || "",
      };
      const url = `${location.origin}${location.pathname}#${btoa(unescape(encodeURIComponent(JSON.stringify(payload))))}`;
      history.replaceState(null, "", url);
      await navigator.clipboard?.writeText(url).catch(() => {});
      flash(button, "✓ Link Copied");
    });
  }
  const copyButton = document.querySelector(".copy-set-action");
  if (copyButton && !copyButton.dataset.actionBound) {
    copyButton.dataset.actionBound = "true";
    copyButton.addEventListener("click", async () => {
      const targetSide = currentResultContext ? applyTargetCardKey(currentResultContext.path) : "defender";
      let text = stripAbilityEnabled(document.querySelector(`[data-set-card="${targetSide}"] .raw-editor`)?.value || "");
      const best = currentResultContext?.entries?.[0];
      if (best?.sp_line) {
        const sps = parseSet(`Applied\n${best.sp_line}`).sps;
        text = replaceOrInsertLine(text, /^(SPs|EVs):/i, fullSpsLine(sps));
        if (best.nature && best.nature !== "Any") {
          text = replaceOrInsertLine(text, / Nature$/i, `${best.nature} Nature`);
        }
      }
      await navigator.clipboard?.writeText(text).catch(() => {});
      flash(copyButton, "✓ Set Copied");
    });
  }
  const downloadButton = document.querySelector(".download-json-action");
  if (downloadButton && !downloadButton.dataset.actionBound) {
    downloadButton.dataset.actionBound = "true";
    downloadButton.addEventListener("click", () => {
      if (!lastResultData) return;
      const blob = new Blob([JSON.stringify(lastResultData, null, 2)], { type: "application/json" });
      const link = document.createElement("a");
      link.href = URL.createObjectURL(blob);
      link.download = "spreadlab-result.json";
      link.click();
      setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    });
  }
}

function initShare() {
  bindShareButton();
  try {
    if (location.hash.length > 1) {
      const payload = JSON.parse(decodeURIComponent(escape(atob(location.hash.slice(1)))));
      const attacker = document.querySelector('[data-set-card="attacker"] .raw-editor');
      const defender = document.querySelector('[data-set-card="defender"] .raw-editor');
      if (attacker && payload.a) attacker.value = payload.a;
      if (defender && payload.d) defender.value = payload.d;
      for (const side of ["attacker", "defender"]) {
        const text = side === "attacker" ? payload.a : payload.d;
        if (text) {
          const enabled = payload[`${side}AbilityEnabled`] ?? parseSet(text).abilityEnabled ?? true;
          setChecked(`[data-set-card="${side}"] [data-ability-toggle]`, enabled);
          document.querySelector(`[data-set-card="${side}"] .raw-editor`).value = stripAbilityEnabled(text);
        }
      }
      if (payload.m) document.querySelector('[name="move_name"]').value = payload.m;
    }
  } catch (_) {}
}

function selectedCrit() {
  const move = document.querySelector('[name="move_name"]')?.value || "";
  return document.querySelector(`[data-crit-move="${cssEscape(move)}"]`)?.checked || false;
}

function syncToggleLabels() {
  document.querySelectorAll("[data-toggle-group] label").forEach((label) => {
    const input = label.querySelector("input");
    if (input) label.classList.toggle("is-on", input.checked);
  });
}

function autoRun() {
  scheduleRun(false);
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[ch]));
}

function escapeAttr(value) {
  return escapeHtml(value).replace(/`/g, "&#96;");
}

function parseBool(value) {
  return ["true", "on", "1", "yes"].includes(String(value).trim().toLowerCase());
}

function displayStatus(value) {
  const key = normalizeName(value);
  if (key === "brn" || key === "burn" || key === "burned") return "Burned";
  if (key === "par" || key === "paralyzed") return "Paralyzed";
  if (key === "psn" || key === "poison" || key === "poisoned") return "Poisoned";
  if (key === "tox" || key === "badlypoisoned") return "Badly Poisoned";
  if (key === "slp" || key === "sleep" || key === "asleep") return "Asleep";
  if (key === "drowsy") return "Drowsy";
  if (key === "frz" || key === "frozen") return "Frozen";
  return "Healthy";
}

function normalizeName(value) {
  return String(value || "").toLowerCase().replace(/[^a-z0-9]+/g, "");
}

function megaAlias(value) {
  const name = String(value || "");
  if (name.endsWith("-Mega")) return `Mega ${name.slice(0, -5)}`;
  return name.replace("-Mega-", " Mega ");
}

function initResultsSizing() {
  resultsPanel()?.style.removeProperty("--results-height");
  document.querySelectorAll(".poke-card").forEach((card) => card.style.removeProperty("min-height"));
}

// Start metadata during deferred-script execution, before DOMContentLoaded.
const catalogReady = Promise.all([loadPokemonList(), loadSpeciesAbilities()]);
const typesReady = Promise.all([loadMoveTypes(), loadSpeciesTypes()]);
const itemsReady = loadItemList();
const movesReady = loadMoveList();

document.addEventListener("DOMContentLoaded", () => {
  restoreState();
  initShare();
  initRun();
  initApplyActions();
  initSetLibraries();
  initAppShell();
  initToggles();
  initPersistentInputs();
  initPokemonSelectors();
  initFormSelectors();
  initItemSelectors();
  initSpBoxes();
  initBoostBoxes();
  initAbilityToggles();
  initNatures();
  initStatuses();
  initRawEditors();
  applyRestoredDynamicState();
  saveState();
  initMoves();
  initSwap();
  initSpeculativeLoading();
  initResultsSizing();
  document.querySelector(".workspace")?.addEventListener("input", syncStatPresentation);
  syncStatPresentation();
  autoRun();

  // Catalogs hydrate their own controls; a slow move list cannot block the shell.
  catalogReady.then(() => {
    refreshBuiltInSets();
    document.querySelectorAll("[data-pokemon-combobox]").forEach(combo => {
      renderPokemonOptions(combo.querySelector("[data-pokemon-selector]"), combo.querySelector("[data-pokemon-options]"), true);
    });
    document.querySelectorAll(".raw-editor").forEach(syncRawEditor);
  });
  typesReady.then(() => {
    document.querySelectorAll(".raw-editor").forEach(syncRawEditor);
  });
  itemsReady.then(() => {
    document.querySelectorAll("[data-item-combobox]").forEach(combo => {
      renderItemOptions(combo.querySelector("[data-item-selector]"), combo.querySelector("[data-item-options]"), true);
    });
  });
  movesReady.then(renderMoveSelector);
});

const speculativeSelector = '.mode-tabs a[href], [data-pokemon-option], [data-item-option], [data-library-set]';
const speculativeQueue = [];
const speculativeUrls = new Set();
let speculativeActive = 0;
let speculativeTimer = null;
let speculativeTarget = null;

function canSpeculate() {
  const connection = navigator.connection;
  return !connection?.saveData && !["slow-2g", "2g", "3g"].includes(connection?.effectiveType);
}

function queueSpeculativeUrl(url, documentRequest = false) {
  if (!canSpeculate() || speculativeUrls.has(url) || speculativeQueue.length >= 8) return;
  // Bound the per-page budget as well as simultaneous work.
  if (speculativeUrls.size >= 64) return;
  speculativeUrls.add(url);
  speculativeQueue.push({ url, documentRequest });
  drainSpeculativeQueue();
}

function drainSpeculativeQueue() {
  while (speculativeActive < 2 && speculativeQueue.length && canSpeculate()) {
    const { url, documentRequest } = speculativeQueue.shift();
    speculativeActive++;
    const resource = documentRequest ? document.createElement("link") : new Image();
    let timeout;
    let finished = false;
    const finish = (failed = false) => {
      if (finished) return;
      finished = true;
      clearTimeout(timeout);
      resource.onload = resource.onerror = null;
      if (documentRequest) resource.remove();
      if (failed) speculativeUrls.delete(url);
      speculativeActive--;
      drainSpeculativeQueue();
    };
    resource.onload = () => finish();
    resource.onerror = () => finish(true);
    if (documentRequest) {
      resource.rel = "prefetch";
      resource.as = "document";
      resource.href = url;
      document.head.append(resource);
    } else {
      resource.fetchPriority = "low";
      resource.src = url;
    }
    // A browser can ignore a prefetch hint without firing an event.
    if (documentRequest) timeout = setTimeout(() => finish(true), 15000);
  }
}

function warmSetSprites(text) {
  const parsed = parseSet(setToMegaFormFromItem(text));
  queueSpeculativeUrl(`/api/sprite/${encodeURIComponent(parsed.name)}?v=static-1`);
  queueSpeculativeUrl(`/api/item-sprite/${encodeURIComponent(parsed.item || "None")}`);
}

function speculateFor(target) {
  if (!target?.isConnected || !canSpeculate()) return;
  if (target.matches('.mode-tabs a[href]')) {
    const url = new URL(target.href, location.href);
    if (url.origin === location.origin && ["/survive", "/ko"].includes(url.pathname) && url.pathname !== location.pathname) {
      queueSpeculativeUrl(url.href, true);
    }
    return;
  }
  if (target.hasAttribute("data-library-set")) {
    const set = [...builtInSets, ...savedSets].find(entry => entry.id === target.dataset.librarySet);
    if (set) warmSetSprites(set.text);
    return;
  }
  const card = target.closest("[data-set-card]");
  if (!card) return;
  if (target.hasAttribute("data-item-option")) {
    queueSpeculativeUrl(`/api/item-sprite/${encodeURIComponent(target.dataset.itemName)}`);
    return;
  }
  const name = defaultSpeciesForBase(target.dataset.pokemonName);
  const setId = target.dataset.setId;
  const set = setId && setId !== "blank"
    ? [...builtInSets, ...savedSets].find(entry => entry.id === setId)
    : setId === "blank" ? null : setsForPokemon(name).builtIn[0] || setsForPokemon(target.dataset.pokemonName).builtIn[0];
  let text = set?.text || buildBlankPokemonSet(card, name);
  const stone = !set && setId !== "blank" && megaStoneForPokemon(name);
  if (stone) text = setFirstLineItem(text, stone);
  warmSetSprites(text);
}

function cancelSpeculation(target) {
  if (target && target !== speculativeTarget) return;
  clearTimeout(speculativeTimer);
  speculativeTimer = null;
  speculativeTarget = null;
}

function scheduleSpeculation(target) {
  cancelSpeculation();
  if (!target || !canSpeculate()) return;
  speculativeTarget = target;
  speculativeTimer = setTimeout(() => {
    speculativeTimer = null;
    speculateFor(target);
  }, 120);
}

function initSpeculativeLoading() {
  const targetFor = event => event.target.closest?.(speculativeSelector);
  document.addEventListener("pointerover", event => {
    if (event.pointerType === "touch") return;
    const target = targetFor(event);
    if (target && !target.contains(event.relatedTarget)) scheduleSpeculation(target);
  });
  document.addEventListener("pointerout", event => {
    const target = targetFor(event);
    if (target && !target.contains(event.relatedTarget)) cancelSpeculation(target);
  });
  document.addEventListener("focusin", event => scheduleSpeculation(targetFor(event)));
  document.addEventListener("focusout", event => cancelSpeculation(targetFor(event)));
  window.addEventListener("pagehide", () => {
    cancelSpeculation();
    speculativeQueue.length = 0;
  });
}

window.addEventListener("pagehide", saveStateNow);
