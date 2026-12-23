//! Paquetes de cheats por motor: cuando REX reconoce el motor del juego conectado,
//! la ventana de trucos muestra los cheats que sirven para ESE motor.
//! - Búsqueda guiada con solo las formas (y la envoltura) en que el motor guarda números.
//! - Unity: atajos que encuentran los datos por su nombre (unity.rs).
//! - RPG Maker MV/MZ y Ren'Py: recordatorio del menú dentro del juego (modmenu.rs).
//! Ren'Py es básico a propósito: se reconoce y se ofrece la búsqueda normal.
//! Autor: CAZU.

use super::guiada::{Codif, Molde};
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Truco {
    pub icono: &'static str,
    pub nombre: &'static str,
    /// "guiado" (dato = qué buscar: Dinero, Vida…), "unity" (dato = nombres de campos)
    /// o "menu" (dato = tecla del menú dentro del juego).
    pub tipo: &'static str,
    pub dato: &'static str,
}

#[derive(Serialize, Clone, Debug)]
pub struct Paquete {
    /// Familia del motor (clave estable para la interfaz): unity, godot, gamemaker, rpgmv…
    pub familia: &'static str,
    pub resumen: &'static str,
    pub trucos: Vec<Truco>,
    #[serde(skip)]
    pub formas: Vec<Codif>,
    #[serde(skip)]
    pub molde: Molde,
}

const fn guiado(icono: &'static str, nombre: &'static str, dato: &'static str) -> Truco {
    Truco { icono, nombre, tipo: "guiado", dato }
}

fn basicos() -> Vec<Truco> {
    vec![guiado("💰", "Dinero", "Dinero"), guiado("❤", "Vida", "Vida"), guiado("⚡", "Energía / maná", "Energía"), guiado("🎒", "Objetos", "Objeto"), guiado("⭐", "Experiencia", "Experiencia")]
}

/// Familias por palabras del nombre del motor (motores.rs, reglas de SteamDB o guiada).
/// Son datos: para reconocer un motor más basta añadir su palabra en la familia que toca.
/// El orden importa: lo más concreto va antes (Tyrano antes que NW.js, Artemis antes que entero).
const FAMILIAS: &[(&str, &[&str])] = &[
    ("unity", &["unity"]),
    ("godot", &["godot"]),
    ("gamemaker", &["gamemaker", "game maker"]),
    ("unreal", &["unreal"]),
    ("renpy", &["ren'py", "renpy"]),
    ("tyrano", &["tyrano"]),
    ("rpgmv", &["rpg maker mv", "rpg maker mz", "nw.js", "electron"]),
    ("entero", &["rpg maker 2000", "rpg maker 2003"]),
    ("rpgvx", &["rpg maker xp", "rpg maker vx"]),
    // JavaScript en el navegador (V8): como MV/MZ, enteros pequeños ×2 o decimales dobles.
    ("html5", &["construct", "phaser", "gdevelop", "babylon", "visual novel maker", "pixi", "html5", "choicescript", "sakanagl", "playfirst"]),
    // C# y .NET: enteros y decimales de 4 bytes, a veces dobles.
    ("dotnet", &["xna", "fna", "monogame", "stride", "flatredball", "bakin", "smilegamebuilder", "smile game builder", "flexi"]),
    // Lua: casi todo son decimales dobles (Lua 5.3+ también enteros de 8 bytes).
    ("lua", &["love2d", "löve", "love", "defold", "solar2d", "corona", "gideros", "pico8", "artemis"]),
    // Flash/AIR y Haxe: enteros de 4 bytes o decimales dobles.
    ("flash", &["adobe air", "flash", "lime", "openfl", "hashlink", "haxe", "stencyl"]),
    ("python", &["pygame", "panda3d"]),
    ("java", &["jmonkey", "libgdx", "java"]),
    // Motores que guardan casi todo como enteros de 4 bytes.
    ("entero", &[
        "wolf", "alicesoft", "system 4", "srpg", "kirikiri", "siglus", "bgi", "ethornell", "catsystem",
        "nscripter", "yu-ris", "qlie", "lightvn", "bkengine", "adventuregamestudio", "adventure game studio", "wintermute", "clickteam", "agi",
        "visionaire", "danmakufu", "iriszoom", "kmy", "ifaction", "001gamecreator",
    ]),
    // Motores 3D nativos (C/C++): enteros y decimales de 4 bytes.
    ("nativo", &[
        "rage", "source", "cryengine", "lumberyard", "idtech", "id tech", "frostbite", "re engine", "re_engine", "redengine", "snowdrop", "anvil",
        "clausewitz", "glacier", "dunia", "4a engine", "4a_engine", "chrome", "diesel", "divinity", "essence", "iw engine", "iw_engine", "realvirtuality",
        "serious", "torque", "ogre", "irrlicht", "unigine", "x-ray", "warscape", "telltale", "katana", "kex", "build", "gzdoom", "goldsource", "lithtech",
        "nitrous", "prism3d", "giants", "asura", "bitsquid", "stingray", "phyre", "eclipse", "s2 engine", "neox", "haemimont", "infernal",
        "zouna", "ubiart", "vision", "c4 engine", "fps creator", "gamegur", "3d gamestudio", "blitz", "coppercube", "xors3d", "shiva", "cobra", "geo-mod",
        "novalogic", "buddha", "argon", "alpha engine", "rayne", "glyphx", "falcoengine", "enginex", "fase", "fbn", "gamebox", "liquid", "silk",
        "marmalade", "popcap", "appgamekit", "cocos", "blender", "virtools", "fusion",
    ]),
];

/// Familia a partir del nombre que dan motores.rs o guiada::motor_de_carpeta.
pub fn familia(motor: &str) -> &'static str {
    let m = motor.to_lowercase();
    FAMILIAS.iter().find(|(_, claves)| claves.iter().any(|c| m.contains(c))).map_or("otro", |(f, _)| f)
}

/// Aviso para juegos con conexión o antitrampas: REX solo avisa, el usuario decide.
pub fn aviso(motor: &str, antitrampas: &[String]) -> String {
    let m = motor.to_lowercase();
    if !antitrampas.is_empty() {
        format!(
            "⚠ Este juego trae antitrampas ({}). Úsalo solo sin conexión y en modo de un jugador: en línea pueden suspender tu cuenta. REX no lo esquiva.",
            antitrampas.join(", ")
        )
    } else if m.contains("gta v") || m.contains("red dead redemption 2") || m.contains("rage") {
        "⚠ Los juegos de Rockstar tienen modo en línea con antitrampas. Usa cheats solo en la historia y sin conexión.".into()
    } else {
        String::new()
    }
}

pub fn paquete(motor: &str) -> Paquete {
    use Codif::*;
    let todas = Codif::TODAS.to_vec();
    let (familia, resumen, mut trucos, formas, molde): (_, _, Vec<Truco>, Vec<Codif>, Molde) = match familia(motor) {
        "unity" => (
            "unity",
            "Unity: REX encuentra los datos por su nombre, sin buscar números. Ten la partida cargada.",
            vec![
                Truco { icono: "💰", nombre: "Dinero", tipo: "unity", dato: "money, Money, gold, Gold, coins, Coins, cash, currency, _money, m_money, _gold, m_gold, _coins, m_coins" },
                Truco { icono: "❤", nombre: "Vida", tipo: "unity", dato: "health, Health, hp, HP, currentHealth, CurrentHealth, _health, m_health, _hp, m_hp, m_currentHealth" },
                Truco { icono: "⚡", nombre: "Energía / maná", tipo: "unity", dato: "stamina, Stamina, energy, Energy, mana, Mana, mp, _stamina, m_stamina, _energy, m_energy, _mana, m_mana" },
                Truco { icono: "⭐", nombre: "Experiencia", tipo: "unity", dato: "experience, Experience, exp, xp, XP, _experience, m_experience, _exp, m_exp, _xp" },
                Truco { icono: "🔫", nombre: "Munición", tipo: "unity", dato: "ammo, Ammo, bullets, currentAmmo, CurrentAmmo, _ammo, m_ammo, m_currentAmmo" },
                Truco { icono: "🧩", nombre: "Todo lo común", tipo: "unity", dato: "" },
            ],
            vec![Entero, Decimal, EnteroGrande, DecimalDoble],
            Molde::Libre,
        ),
        "godot" => (
            "godot",
            "Godot: REX busca solo números de GDScript (con su etiqueta de tipo), así quedan muchos menos resultados. Si no aparece, REX busca de la forma normal solo.",
            basicos(),
            vec![EnteroGrande, DecimalDoble],
            Molde::Godot,
        ),
        "gamemaker" => (
            "gamemaker",
            "GameMaker: REX busca solo números de GML (casi todos son decimales con su etiqueta), así quedan muchos menos resultados.",
            basicos(),
            vec![DecimalDoble, Entero, EnteroGrande],
            Molde::GameMaker,
        ),
        "unreal" => (
            "unreal",
            "Unreal: los números son enteros o decimales de 4 bytes. REX ya busca solo esos.",
            basicos(),
            vec![Entero, Decimal],
            Molde::Libre,
        ),
        "renpy" => (
            "renpy",
            "Ren'Py reconocido. Estas novelas casi no necesitan cheats: usa el menú de REX dentro del juego o la búsqueda normal.",
            vec![Truco { icono: "📋", nombre: "Menú dentro del juego (Insert)", tipo: "menu", dato: "Insert" }, guiado("💰", "Dinero / puntos", "Dinero"), guiado("💗", "Afecto / relación", "Otro")],
            todas.clone(),
            Molde::Libre,
        ),
        "rpgmv" => (
            "rpgmv",
            "RPG Maker MV/MZ: números de JavaScript. Además tienes el menú de trucos dentro del juego.",
            [vec![Truco { icono: "📋", nombre: "Menú dentro del juego (Insert o F7)", tipo: "menu", dato: "Insert" }], basicos()].concat(),
            vec![JsPequeno, JsPequeno64, DecimalDoble],
            Molde::Libre,
        ),
        "rpgvx" => ("rpgvx", "RPG Maker XP/VX/VX Ace: números de Ruby. REX ya busca solo esos.", basicos(), vec![Ruby], Molde::Libre),
        "tyrano" => (
            "tyrano",
            "TyranoScript: novela visual en JavaScript. Usa el menú de REX dentro del juego (variables con buscador) o la búsqueda de números.",
            vec![Truco { icono: "📋", nombre: "Menú dentro del juego (Insert o F7)", tipo: "menu", dato: "Insert" }, guiado("💰", "Dinero / puntos", "Dinero"), guiado("💗", "Afecto / relación", "Otro")],
            vec![JsPequeno, JsPequeno64, DecimalDoble],
            Molde::Libre,
        ),
        "html5" => ("html5", "Juego HTML5 (JavaScript): REX busca solo números de JavaScript.", basicos(), vec![JsPequeno, JsPequeno64, DecimalDoble], Molde::Libre),
        "dotnet" => ("dotnet", "Juego en C#/.NET: enteros y decimales de 4 bytes. REX busca solo esos.", basicos(), vec![Entero, Decimal, DecimalDoble], Molde::Libre),
        "lua" => ("lua", "Juego en Lua: casi todo son decimales dobles. REX busca solo esos.", basicos(), vec![DecimalDoble, EnteroGrande], Molde::Libre),
        "flash" => ("flash", "Juego Flash/AIR o Haxe: enteros o decimales dobles. REX busca solo esos.", basicos(), vec![Entero, DecimalDoble], Molde::Libre),
        "python" => ("python", "Juego en Python: los enteros pequeños se ven como enteros de 4 bytes. REX busca esos y decimales dobles.", basicos(), vec![Entero, DecimalDoble], Molde::Libre),
        "java" => ("java", "Juego en Java: enteros y decimales de 4 u 8 bytes.", basicos(), vec![Entero, Decimal, DecimalDoble], Molde::Libre),
        "nativo" => ("nativo", "Motor 3D nativo: casi todo son enteros o decimales de 4 bytes. REX busca solo esos.", basicos(), vec![Entero, Decimal], Molde::Libre),
        "entero" => ("entero", "Este motor guarda casi todo como enteros: REX busca solo esos.", basicos(), vec![Entero], Molde::Libre),
        _ => ("otro", "REX prueba todas las formas de guardar números, sirve con cualquier juego.", basicos(), todas.clone(), Molde::Libre),
    };
    if !matches!(familia, "renpy" | "unity" | "tyrano") {
        trucos.push(guiado("✏", "Otro número", "Otro"));
    }
    Paquete { familia, resumen, trucos, formas, molde }
}

/// Qué es un dato por su nombre, en palabras sencillas: "goldAmount" → ("💰", "Dinero").
/// Lo usan los cheats de Unity en vivo y el editor de partidas. Datos, no código:
/// para reconocer más nombres basta añadir palabras aquí.
const CATEGORIAS: &[(&str, &str, &[&str], &[&str])] = &[
    // (icono, nombre, palabras que pueden ir dentro del nombre, palabras que deben ir sueltas)
    ("💰", "Dinero", &["money", "gold", "coin", "cash", "currency", "credit", "dinero", "moneda", "funds", "wallet", "diamond", "zeny", "rupee"], &["oro", "gem", "gems", "crystals"]),
    ("❤", "Vida", &["health", "hitpoint", "vida", "salud"], &["hp", "life", "lives", "vidas"]),
    ("⚡", "Energía / maná", &["stamina", "energy", "energia", "aguante"], &["mana", "mp", "sp", "ep"]),
    ("⭐", "Experiencia", &["experience", "experiencia"], &["exp", "xp"]),
    ("📈", "Nivel", &["nivel"], &["level", "lvl", "lv"]),
    ("🧩", "Puntos de habilidad", &["skillpoint", "perkpoint", "attributepoint", "statpoint", "talentpoint", "abilitypoint"], &[]),
    ("🔫", "Munición", &["ammo", "bullet", "municion", "balas"], &["rounds", "clip"]),
    ("💗", "Afecto / relación", &["affection", "relationship", "corruption", "affinity", "afecto"], &["love", "lust", "amor", "trust"]),
];

/// Palabras de un nombre: "m_maxHealth" → ["m", "max", "health"].
fn palabras(n: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev_min = false;
    for c in n.chars() {
        if !c.is_alphanumeric() {
            prev_min = false;
            if !cur.is_empty() {
                v.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if c.is_uppercase() && prev_min && !cur.is_empty() {
            v.push(std::mem::take(&mut cur));
        }
        prev_min = c.is_lowercase() || c.is_ascii_digit();
        cur.extend(c.to_lowercase());
    }
    if !cur.is_empty() {
        v.push(cur);
    }
    v
}

/// (icono, nombre sencillo) de un dato, o None si no es de los comunes. Si es un máximo
/// ("maxHealth"), el nombre lo dice: «Vida (máximo)».
pub fn categoria(nombre: &str) -> Option<(&'static str, String)> {
    let p = palabras(nombre);
    let junto: String = p.concat();
    let (icono, etiqueta, ..) = CATEGORIAS.iter().find(|(_, _, dentro, sueltas)| dentro.iter().any(|d| junto.contains(d)) || p.iter().any(|w| sueltas.contains(&w.as_str())))?;
    let maximo = p.iter().any(|w| w == "max" || w == "maximum" || w == "maxima" || w == "maximo");
    Some((icono, if maximo { format!("{etiqueta} (máximo)") } else { etiqueta.to_string() }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_motor_su_paquete() {
        assert_eq!(paquete("Unity (IL2CPP)").familia, "unity");
        assert_eq!(paquete("Godot").molde, Molde::Godot);
        assert_eq!(paquete("GameMaker").molde, Molde::GameMaker);
        assert_eq!(paquete("RPG Maker VX Ace").formas, vec![Codif::Ruby]);
        assert_eq!(paquete("RPG Maker MZ").trucos[0].tipo, "menu");
        assert_eq!(paquete("Ren'Py").familia, "renpy");
        assert_eq!(paquete("AliceSoft (System 4)").formas, vec![Codif::Entero]);
        assert_eq!(paquete("Desconocido").formas.len(), Codif::TODAS.len());
        // motores de SteamDB y novelas visuales ya tienen familia
        for (m, f) in [
            ("TyranoScript", "tyrano"), ("NW.js / Electron", "rpgmv"), ("Love2D", "lua"), ("Artemis", "lua"), ("MonoGame", "dotnet"), ("XNA", "dotnet"),
            ("Construct", "html5"), ("Adobe AIR", "flash"), ("PyGame", "python"), ("KiriKiri", "entero"), ("SRPG Studio", "entero"),
            ("RAGE (Rockstar) · GTA V", "nativo"), ("Source2", "nativo"), ("RE Engine", "nativo"), ("CryEngine", "nativo"), ("RPG Maker 2000/2003", "entero"), ("RPGMaker", "otro"),
        ] {
            assert_eq!(familia(m), f, "{m}");
        }
        assert!(aviso("Unity (Mono)", &["EasyAntiCheat".into()]).contains("EasyAntiCheat"));
        assert!(aviso("Godot", &[]).is_empty());
    }

    #[test]
    fn nombres_sencillos() {
        assert_eq!(categoria("m_goldAmount"), Some(("💰", "Dinero".into())));
        assert_eq!(categoria("<MaxHealth>k__BackingField"), Some(("❤", "Vida (máximo)".into())));
        assert_eq!(categoria("currentHP"), Some(("❤", "Vida".into())));
        assert_eq!(categoria("skillPoints"), Some(("🧩", "Puntos de habilidad".into())));
        assert_eq!(categoria("playerLevel"), Some(("📈", "Nivel".into())));
        // "mp" o "hp" dentro de otra palabra no cuentan
        assert_eq!(categoria("jumpHeight"), None);
        assert_eq!(categoria("temperature"), None);
        assert_eq!(categoria("shopKeeper"), None);
        assert_eq!(categoria("managementTab"), None);
        assert_eq!(categoria("coronation"), None);
    }
}
