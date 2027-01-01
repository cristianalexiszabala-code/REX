//! Objetos que REX puede poner en el inventario y sus encantamientos — CAZU — GPL-3.0-or-later
//! Solo lo que existe en la versión del mundo: un objeto desconocido desaparece al abrirlo.
use super::nbt::{Grupo, Tag};
use serde::Serialize;

/// Desde aquí (1.13) los objetos tienen los nombres de hoy. Antes REX no toca el inventario.
pub const MINIMA: i32 = 1519;
const V1_20_5: i32 = 3837;
const V1_21: i32 = 3953;
const V1_21_5: i32 = 4325;

#[derive(Serialize, Clone)]
pub struct Objeto { pub id: &'static str, pub nombre: &'static str, pub grupo: &'static str, pub encantable: bool, pub junta: u8 }

/// (grupo, desde qué versión de datos, cuántos caben juntos, «id=nombre» separados por comas)
const LISTA: &[(&str, i32, u8, &str)] = &[
    ("Armas", 0, 1, "diamond_sword=Espada de diamante,iron_sword=Espada de hierro,bow=Arco,crossbow=Ballesta,trident=Tridente,shield=Escudo"),
    ("Armas", 2566, 1, "netherite_sword=Espada de netherita"),
    ("Armas", V1_21, 1, "mace=Maza"),
    ("Armas", 4671, 1, "netherite_spear=Lanza de netherita,diamond_spear=Lanza de diamante"),
    ("Armas", 0, 64, "arrow=Flecha,spectral_arrow=Flecha espectral"),
    ("Herramientas", 2566, 1, "netherite_pickaxe=Pico de netherita,netherite_axe=Hacha de netherita,netherite_shovel=Pala de netherita,netherite_hoe=Azada de netherita"),
    ("Herramientas", 0, 1, "diamond_pickaxe=Pico de diamante,diamond_axe=Hacha de diamante,diamond_shovel=Pala de diamante,diamond_hoe=Azada de diamante,fishing_rod=Caña de pescar,shears=Tijeras,flint_and_steel=Mechero,water_bucket=Cubo de agua,lava_bucket=Cubo de lava,saddle=Montura"),
    ("Herramientas", 2724, 1, "spyglass=Catalejo"),
    ("Herramientas", 0, 64, "compass=Brújula,clock=Reloj,lead=Rienda,name_tag=Etiqueta"),
    ("Armadura", 2566, 1, "netherite_helmet=Casco de netherita,netherite_chestplate=Peto de netherita,netherite_leggings=Pantalones de netherita,netherite_boots=Botas de netherita"),
    ("Armadura", 0, 1, "diamond_helmet=Casco de diamante,diamond_chestplate=Peto de diamante,diamond_leggings=Pantalones de diamante,diamond_boots=Botas de diamante,turtle_helmet=Caparazón de tortuga,elytra=Élitros (volar)"),
    ("Especiales", 0, 1, "totem_of_undying=Tótem de la inmortalidad"),
    ("Especiales", 0, 64, "firework_rocket=Cohete (para los élitros),nether_star=Estrella del Nether,beacon=Faro,dragon_egg=Huevo de dragón,dragon_head=Cabeza de dragón,end_crystal=Cristal del End,experience_bottle=Frasco de experiencia,shulker_shell=Caparazón de shulker,heart_of_the_sea=Corazón del mar,conduit=Canalizador"),
    ("Especiales", 0, 16, "ender_pearl=Perla de ender"),
    ("Especiales", 0, 64, "ender_eye=Ojo de ender"),
    ("Especiales", V1_21, 64, "wind_charge=Carga de viento"),
    ("Materiales", 2566, 64, "netherite_ingot=Lingote de netherita,netherite_block=Bloque de netherita,ancient_debris=Escombros ancestrales"),
    ("Materiales", 0, 64, "diamond=Diamante,diamond_block=Bloque de diamante,emerald=Esmeralda,emerald_block=Bloque de esmeralda,gold_ingot=Lingote de oro,gold_block=Bloque de oro,iron_ingot=Lingote de hierro,iron_block=Bloque de hierro,coal=Carbón,redstone=Redstone,lapis_lazuli=Lapislázuli,quartz=Cuarzo,obsidian=Obsidiana,string=Hilo,leather=Cuero,bone=Hueso,gunpowder=Pólvora,slime_ball=Bola de slime,blaze_rod=Vara de blaze,ghast_tear=Lágrima de ghast,book=Libro"),
    ("Materiales", 2724, 64, "copper_ingot=Lingote de cobre,amethyst_shard=Fragmento de amatista"),
    ("Comida", 0, 64, "golden_apple=Manzana dorada,enchanted_golden_apple=Manzana dorada encantada,golden_carrot=Zanahoria dorada,cooked_beef=Filete,cooked_porkchop=Chuleta de cerdo cocinada,bread=Pan,apple=Manzana"),
    ("Bloques", 0, 64, "oak_log=Tronco de roble,oak_planks=Tablones de roble,cobblestone=Roca,stone=Piedra,stone_bricks=Ladrillos de piedra,bricks=Ladrillos,glass=Cristal,white_wool=Lana blanca,white_concrete=Hormigón blanco,quartz_block=Bloque de cuarzo,dirt=Tierra,sand=Arena,torch=Antorcha,lantern=Farol,glowstone=Piedra luminosa,sea_lantern=Linterna del mar,bookshelf=Librería,ladder=Escalera de mano,sponge=Esponja"),
    ("Útiles", 0, 64, "crafting_table=Mesa de trabajo,furnace=Horno,chest=Cofre,ender_chest=Cofre de ender,anvil=Yunque,enchanting_table=Mesa de encantamientos,brewing_stand=Soporte para pociones,hopper=Tolva,piston=Pistón,sticky_piston=Pistón pegajoso,tnt=Dinamita,rail=Raíl,powered_rail=Raíl propulsor"),
    ("Útiles", 0, 1, "white_bed=Cama blanca,shulker_box=Caja de shulker"),
];

/// Lo que llegó en la 1.14; el resto ya estaba en la 1.13.
const DE_1_14: &[&str] = &["crossbow", "lantern"];

pub fn lista(dv: i32) -> Vec<Objeto> {
    if dv < MINIMA { return vec![]; }
    LISTA.iter().filter(|g| dv >= g.1).flat_map(|g| g.3.split(',').filter_map(move |x| {
        let (id, nombre) = x.split_once('=')?;
        (dv >= 1952 || !DE_1_14.contains(&id)).then(|| Objeto { id, nombre, grupo: g.0, encantable: !encantos(id, dv).is_empty(), junta: g.2 })
    })).collect()
}

/// Los mejores encantamientos que pueden ir juntos en ese objeto.
fn encantos(id: &str, dv: i32) -> Vec<(&'static str, i16)> {
    let fin = id.rsplit('_').next().unwrap_or(id);
    let mut v: Vec<(&str, i16)> = match fin {
        "sword" => vec![("sharpness", 5), ("looting", 3), ("fire_aspect", 2), ("knockback", 2), (if dv >= V1_20_5 { "sweeping_edge" } else { "sweeping" }, 3)],
        "spear" => vec![("sharpness", 5), ("looting", 3), ("fire_aspect", 2), ("knockback", 2), ("lunge", 3)],
        "mace" => vec![("density", 5), ("wind_burst", 3), ("fire_aspect", 2)],
        "pickaxe" | "shovel" | "hoe" => vec![("efficiency", 5), ("fortune", 3)],
        "axe" => vec![("efficiency", 5), ("fortune", 3), ("sharpness", 5)],
        "bow" => vec![("power", 5), ("punch", 2), ("flame", 1)],
        "crossbow" => vec![("quick_charge", 3), ("multishot", 1)],
        "trident" => vec![("loyalty", 3), ("impaling", 5), ("channeling", 1)],
        "rod" if id == "fishing_rod" => vec![("luck_of_the_sea", 3), ("lure", 3)],
        "shears" => vec![("efficiency", 5)],
        "helmet" => vec![("protection", 4), ("respiration", 3), ("aqua_affinity", 1)],
        "chestplate" => vec![("protection", 4)],
        "leggings" => vec![("protection", 4), ("swift_sneak", 3)],
        "boots" => vec![("protection", 4), ("feather_falling", 4), ("depth_strider", 3), ("soul_speed", 3)],
        "elytra" | "shield" => vec![],
        _ => return vec![],
    };
    v.extend([("unbreaking", 3), ("mending", 1)]);
    v.retain(|e| dv >= match e.0 { "soul_speed" => 2566, "swift_sneak" => 3105, _ => 0 });
    v
}

/// El objeto como lo guarda esa versión de Minecraft, listo para el inventario.
pub fn crear(id: &str, cantidad: u8, encantado: bool, casilla: i8, dv: i32) -> Grupo {
    let mut g = Grupo::default();
    g.poner("Slot", Tag::Byte(casilla));
    g.poner("id", Tag::texto(&format!("minecraft:{id}")));
    let e = if encantado { encantos(id, dv) } else { vec![] };
    if dv >= V1_20_5 {
        g.poner("count", Tag::Int(cantidad as i32));
        if !e.is_empty() {
            let mut n = Grupo::default();
            for (k, l) in e { n.poner(&format!("minecraft:{k}"), Tag::Int(l as i32)); }
            if dv < V1_21_5 { let mut x = Grupo::default(); x.poner("levels", Tag::Grupo(n)); n = x; }
            let mut c = Grupo::default();
            c.poner("minecraft:enchantments", Tag::Grupo(n));
            g.poner("components", Tag::Grupo(c));
        }
    } else {
        g.poner("Count", Tag::Byte(cantidad as i8));
        if !e.is_empty() {
            let l = e.into_iter().map(|(k, l)| { let mut x = Grupo::default(); x.poner("id", Tag::texto(&format!("minecraft:{k}"))); x.poner("lvl", Tag::Short(l)); Tag::Grupo(x) }).collect();
            let mut t = Grupo::default();
            t.poner("Enchantments", Tag::Lista(10, l));
            g.poner("tag", Tag::Grupo(t));
        }
    }
    g
}
