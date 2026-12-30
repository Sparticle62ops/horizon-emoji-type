// Bundled default emoji packs, embedded as string constants so the package
// archive stays within the allowed native package layout (no non-Rust files
// under src/).

pub const LETTERS_YAML: &str = r##"name: Letter Emojis
description: Enclosed alphabet letters as emoji codes
type: bundled
emojis:
  za: "ⓐ"
  zb: "ⓑ"
  zc: "ⓒ"
  zd: "ⓓ"
  ze: "ⓔ"
  zf: "ⓕ"
  zg: "ⓖ"
  zh: "ⓗ"
  zi: "ⓘ"
  zj: "ⓙ"
  zk: "ⓚ"
  zl: "ⓛ"
  zm: "ⓜ"
  zn: "ⓝ"
  zo: "ⓞ"
  zp: "ⓟ"
  zq: "ⓠ"
  zr: "ⓡ"
  zs: "ⓢ"
  zt: "ⓣ"
  zu: "ⓤ"
  zv: "ⓥ"
  zw: "ⓦ"
  zx: "ⓧ"
  zy: "ⓨ"
  zz: "ⓩ"
  za_: "Ⓐ"
  zb_: "Ⓑ"
  zc_: "Ⓒ"
  zd_: "Ⓓ"
  ze_: "Ⓔ"
  zf_: "Ⓕ"
  zg_: "Ⓖ"
  zh_: "Ⓗ"
  zi_: "Ⓘ"
  zj_: "Ⓙ"
  zk_: "Ⓚ"
  zl_: "Ⓛ"
  zm_: "Ⓜ"
  zn_: "Ⓝ"
  zo_: "Ⓞ"
  zp_: "Ⓟ"
  zq_: "Ⓠ"
  zr_: "Ⓡ"
  zs_: "Ⓢ"
  zt_: "Ⓣ"
  zu_: "Ⓤ"
  zv_: "Ⓥ"
  zw_: "Ⓦ"
  zx_: "Ⓧ"
  zy_: "Ⓨ"
  zz_: "Ⓩ"
"##;

pub const MINECRAFT_YAML: &str = r##"name: Minecraft Emojis
description: Various popular Minecraft emojis and symbols
type: bundled
emojis:
  # Tools
  bucket: "🪣"
  shears: "✂"
  flag: "⚑"
  bell: "🔔"
  hunger: "🍖"

  # Face
  happy: "☺"
  happy_filled: "☻"
  sad: "☹"
  skull: "☠"

  # Tool
  pickaxe: "⛏"
  axe: "🪓"
  fishing: "🎣"
  umbrella: "☂"

  # Combat
  trident: "🔱"
  sword: "🗡"
  shield: "🛡"
  swords: "⚔"
  bow: "🏹"

  # Potion
  potion: "🧪"
  splash: "⚗"

  # Mark
  copyright: "©"
  registered: "®"
  protected: "℗"
  trademark: "™"

  # Globe
  globe: "🌍"
  globe2: "🌎"
  globe3: "🌏"

  # Water
  anchor: "⚓"
  wave: "🌊"

  # Sex
  male: "♂"
  female: "♀"
  intersex: "⚥"

  # Direction
  left: "⏴"
  right: "⏵"
  up: "⏶"
  down: "⏷"
  hand_left: "☜"
  hand_right: "☞"
  swap: "⇄"

  # Culture
  ying_yang: "☯"
  peace: "☮"

  # Weather
  sun: "☀"
  cloud: "☁"
  comet: "☄"
  moon: "☽"
  snowman: "⛄"
  snowman_snow: "☃"
  storm: "⛈"
  snowflake: "❄"
  lightning: "⚡"

  # Control
  eject: "⏏"
  fast_forward: "⏩"
  fast_backward: "⏪"
  to_end: "⏭"
  to_start: "⏮"
  play_pause: "⏯"
  pause: "⏸"
  power_on: "⏻"
  power_off: "⏼"

  # Flag
  black_flag: "⚐"

  # Boolean
  box: "☐"
  box_yes: "☑"
  box_no: "☒"
  yes: "✔"
  no: "✘"

  # Shape
  square_solid: "⏹"
  square: "□"
  circle_solid: "⏺"
  circle: "○"
  cross: "❌"
  heart: "❤"
  heart_exclamation: "❣"
  triangle_solid: "▲"
  triangle: "△"
  diamond_solid: "◆"
  diamond: "◇"
  looped_square: "⌘"
  target: "◎"
  star1: "★"
  star2: "☆"
  star3: "⭐"

  # Misc
  fire: "🔥"
  unknown: "�"
  house: "⌂"
  clock: "⌚"
  warning: "⚠"
  envelope: "✉"
  pencil: "✎"
  degree: "°"
  hourglass: "⌛"
  hourglass_full: "⏳"

  # Cards
  suit_spade_solid: "♠"
  suit_spade: "♤"
  suit_heart_solid: "♥"
  suit_heart: "♡"
  suit_club_solid: "♣"
  suit_club: "♧"
  suit_diamond_solid: "♦"
  suit_diamond2: "♢"

  # Music
  note_crotchet: "♩"
  note_quaver: "♪"
  note_quavers: "♫"
  note_semiquavers: "♬"
  note_flat: "♭"
  note_neutral: "♮"

  # Dice
  dice1: "⚀"
  dice2: "⚁"
  dice3: "⚂"
  dice4: "⚃"
  dice5: "⚄"
  dice6: "⚅"

  # Shading
  shade0: "▀"
  shade1: "▄"
  shade2: "█"
  shade3: "▌"
  shade4: "▐"
  shade5: "░"
  shade6: "▒"
  shade7: "▓"
"##;

pub const TEXT_ART_FACES_YAML: &str = r##"name: Text Art Faces
description: Collection of expressive ASCII-style text emoticons
type: bundled
emojis:
  face_surprised: "(°_°)"
  face_skeptical: "(ㆆ_ㆆ)"
  face_wide_eyed: "(O_O)"
  face_disapproving: "(ಠ_ಠ)"
  face_cute_smile: "(｡◕‿‿◕｡)"
  face_sly_smile: "(-‿-)"
  face_happy: "(◠‿◠)"
  face_flower_smile: "(✿◠‿◠)"
  face_confused: "(°o•)"
  bear_neutral: "ʕ·ᴥ·ʔ"
  bear_hug: "ʕっ·ᴥ·ʔっ"
  bear_love: "ʕ♥ᴥ♥ʔ"
  bird_face: "(°v°)"
  cat_face: "(°ᴥ°)"
  dog_face: "(◕ᴥ◕ʋ)"
  face_cheer1: "※\\(^o^)/※"
  face_cheer2: "*(^_^)*"
  face_cool1: "(⌐■_■)"
  face_cool2: "(•_•) ( •_•)>⌐■-■ (⌐■_■)"
  face_creep: "ԅ(≖‿≖ԅ)"
  face_cry: "(╥﹏╥)"
  face_dance1: "ᕕ(⌐■_■)ᕗ"
  face_dance2: "ᕕ( ᐛ ) ᕗ"
  face_table1: "(╯°□°)╯︵ ┻━┻"
  face_table2: "┳━┳ノ(°_°ノ)"
  face_table_minecraft: "(╯°□°)╯︵ ʇɟɐɹɔǝuᴉɯ"
  face_table_mojang: "(╯°□°)╯︵ ƃuɐɾoɯ"
  face_shrug: "¯\\_(ツ)_/¯"
  face_shrug_confused: "¯\\(°_o)/¯"
  face_gimme: "༼ つ◕_◕༽つ"
  face_lol: "L(°O°L)"
  face_zoidberg: "(V)(°,,,°)(V)"
  face_fly: "─=≡Σ((つ•ω•)つ"
"##;
