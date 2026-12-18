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

/// Familia a partir del nombre que dan motores.rs o guiada::motor_de_carpeta.
pub fn familia(motor: &str) -> &'static str {
    let m = motor.to_lowercase();
    let tiene = |t: &str| m.contains(t);
    if tiene("unity") {
        "unity"
    } else if tiene("godot") {
        "godot"
    } else if tiene("gamemaker") || tiene("game maker") {
        "gamemaker"
    } else if tiene("unreal") {
        "unreal"
    } else if tiene("ren'py") || tiene("renpy") {
        "renpy"
    } else if tiene("rpg maker mv") || tiene("rpg maker mz") || tiene("nw.js") || tiene("electron") {
        "rpgmv"
    } else if tiene("rpg maker xp") || tiene("rpg maker vx") {
        "rpgvx"
    } else if tiene("rpg maker 2000") || tiene("rpg maker 2003") || tiene("wolf") || tiene("alicesoft") || tiene("system 4") {
        "entero"
    } else {
        "otro"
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
        "entero" => ("entero", "Este motor guarda casi todo como enteros: REX busca solo esos.", basicos(), vec![Entero], Molde::Libre),
        _ => ("otro", "Motor sin paquete propio: REX prueba todas las formas.", basicos(), todas.clone(), Molde::Libre),
    };
    if familia != "renpy" && familia != "unity" {
        trucos.push(guiado("✏", "Otro número", "Otro"));
    }
    Paquete { familia, resumen, trucos, formas, molde }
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
    }
}
