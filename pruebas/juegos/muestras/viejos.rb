# Juego de muestra «El bosque» para RPG Maker XP, VX y VX Ace, hecho por REX (textos propios).
# Uso: ruby viejos.rb xp|vx|ace <carpeta>
# Trae un guion propio y corto (no los de RPG Maker, que no son libres): muestra los diálogos,
# guarda la partida y anota en testigo.jsonl lo que se ve. Lo ejecuta mkxp-z (libre). CAZU
require 'zlib'; require 'json'; require 'fileutils'
motor, dir = ARGV
EXT = { 'xp' => 'rxdata', 'vx' => 'rvdata', 'ace' => 'rvdata2' }.fetch(motor)

class Table
  def initialize(x, y = 1, z = 1); @x, @y, @z = x, y, z; end
  def _dump(_) = [3, @x, @y, @z, @x * @y * @z].pack('l<5') + "\0\0" * (@x * @y * @z)
end
class Color; def _dump(_) = [255.0, 255.0, 255.0, 255.0].pack('E4'); end
class Tone;  def _dump(_) = [0.0, 0.0, 0.0, 0.0].pack('E4'); end

# Crea la clase RPG::X (si falta) y un objeto con esos datos.
module RPG; end
def rpg(nombre, **v)
  m = RPG; nombre.split('::').each { |p| m = m.const_defined?(p, false) ? m.const_get(p) : m.const_set(p, Class.new) }
  o = m.allocate; v.each { |k, x| o.instance_variable_set("@#{k}", x) }; o
end
def cmd(c, i, *p) = rpg('EventCommand', code: c, indent: i, parameters: p)
def son = $son ||= (EXT == 'rxdata' ? rpg('AudioFile', name: '', volume: 80, pitch: 100) : rpg('BGM', name: '', volume: 80, pitch: 100))

ace, xp = motor == 'ace', motor == 'xp'
cuadro = lambda do |i, *l|
  next l.each_with_index.map { |t, k| cmd(k.zero? ? 101 : 401, i, t) } if xp
  [cmd(101, i, '', 0, 0, 2)] + l.map { |t| cmd(401, i, t) }
end
lista = [
  *cuadro.(0, 'Welcome to the forest, \\C[2]traveler\\C[0]. The', 'road is long and the night is cold.'),
  *cuadro.(0, 'Take this money, you will need it.'),
  cmd(125, 0, 0, 0, 350),
  cmd(102, 0, ['Thank you!', 'Leave me alone'], 2),
  cmd(402, 0, 0, 'Thank you!'), *cuadro.(1, 'You are very kind.'), cmd(0, 1),
  cmd(402, 0, 1, 'Leave me alone'), cmd(0, 1), cmd(404, 0), cmd(0, 0)
]
pagina = rpg('Event::Page', condition: rpg('Event::Page::Condition', switch1_valid: false), graphic: rpg('Event::Page::Graphic', character_name: ''), move_type: 0, move_route: rpg('MoveRoute', repeat: true, skippable: false, list: []), trigger: 3, list: lista)
mapa = rpg('Map', tileset_id: 1, width: 20, height: 15, display_name: 'Whispering Forest', autoplay_bgm: false, bgm: son, autoplay_bgs: false, bgs: son, encounter_list: [], encounter_step: 30, data: Table.new(20, 15, ace ? 4 : 3), events: { 1 => rpg('Event', id: 1, name: 'EV001', x: 5, y: 5, pages: [pagina]) })
cosa = ->(c, n, d) { [nil, rpg(c, id: 1, name: n, description: d, icon_name: '', icon_index: 0, price: 50, note: '')] }
sistema = { magic_number: 1, party_members: [1], elements: [nil, 'Physical'], switches: [nil, 'Met the old man'], variables: [nil, 'Friendship'], title_bgm: son, battle_bgm: son, start_map_id: 1, start_x: 8, start_y: 6, _: 0 }
if xp
  sistema[:words] = rpg('System::Words', gold: 'Gold', hp: 'HP', sp: 'SP', str: 'Strength', dex: 'Dexterity', agi: 'Agility', int: 'Wisdom', atk: 'Attack', pdef: 'Defense', mdef: 'Magic Defense', weapon: 'Weapon', armor1: 'Shield', armor2: 'Helmet', armor3: 'Armor', armor4: 'Ring', attack: 'Attack', skill: 'Skill', guard: 'Guard', item: 'Item', equip: 'Equip')
else
  sistema.merge!(game_title: 'The Whispering Forest', version_id: 1, currency_unit: 'G', skill_types: [nil, 'Magic'], weapon_types: [nil, 'Sword'], armor_types: [nil, 'Shield'])
  sistema[:terms] = ace ? rpg('System::Terms', basic: %w[Level Lv HP HP MP MP TP TP], params: %w[Health Magic Attack Defense Spirit Resistance Agility Luck], etypes: %w[Weapon Shield Head Body Accessory], commands: ['Fight', 'Escape', 'Attack', 'Guard', 'Item', 'Skill', 'Equip', 'Status', 'Formation', 'Save', 'Game End', nil, 'Weapon', 'Armor', 'Key Item', 'Change', 'Optimize', 'Clear', 'New Game', 'Continue', 'Shutdown', 'To Title', 'Cancel']) : rpg('System::Terms', level: 'Level', hp: 'HP', mp: 'MP', atk: 'Attack', def: 'Defense', spi: 'Spirit', agi: 'Agility', weapon: 'Weapon', armor1: 'Shield', armor2: 'Helmet', armor3: 'Armor', armor4: 'Accessory', fight: 'Fight', escape: 'Escape', attack: 'Attack', skill: 'Skill', guard: 'Guard', item: 'Item', equip: 'Equip', status: 'Status', save: 'Save', game_end: 'Game End', new_game: 'New Game', continue: 'Continue', shutdown: 'Shutdown', to_title: 'To Title', cancel: 'Cancel')
end
sistema.delete(:_)
actor = { id: 1, name: 'Harold', class_id: 1, initial_level: 1, character_name: '', battler_name: '', face_name: '', note: '' }
actor.merge!(nickname: 'The Brave', description: 'A young man who left his village.') if ace
datos = {
  'System' => rpg('System', **sistema), 'Map001' => mapa, 'MapInfos' => { 1 => rpg('MapInfo', name: 'MAP001', parent_id: 0, order: 1) },
  'Actors' => [nil, rpg('Actor', **actor)], 'Classes' => [nil, rpg('Class', id: 1, name: 'Hero', note: '')],
  'Skills' => cosa.('Skill', 'Healing Light', 'Restores the health of one ally.'), 'Items' => cosa.('Item', 'Healing Potion', 'A red potion that heals wounds.'),
  'Weapons' => cosa.('Weapon', 'Wooden Sword', 'Better than nothing.'), 'Armors' => cosa.('Armor', 'Leather Shield', 'Smells like a cow.'),
  'Enemies' => [nil, rpg('Enemy', id: 1, name: 'Angry Slime', note: '')], 'Troops' => [nil, rpg('Troop', id: 1, name: 'Slime*1', members: [], pages: [])],
  'States' => [nil, rpg('State', id: 1, name: 'Knocked Out', note: '', message1: ' has fallen!', message2: '', message3: '', message4: ' revives!')],
  'Animations' => [nil], 'Tilesets' => [nil, rpg('Tileset', id: 1, name: 'Forest', tileset_name: '')],
  'CommonEvents' => [nil, rpg('CommonEvent', id: 1, name: '', trigger: 0, switch_id: 1, list: [cmd(0, 0)])]
}

guion = <<'RUBY'
# Guion propio de REX: enseña los diálogos del mapa 1, guarda y anota lo que se ve.
EXT = '%EXT%'
module RPG; end
%CLASES%
class Game_Party; attr_accessor :gold, :steps; def initialize; @gold = 0; @steps = 12; end; end
def esc(s); '"' + s.to_s.gsub('\\') { '\\\\' }.gsub('"') { '\\"' }.gsub("\n") { '\\n' } + '"'; end
def anota(que, v); File.open('testigo.jsonl', 'ab') { |f| f.write("{\"que\":#{esc(que)},\"valor\":#{v}}\n") }; end
def v(o, n); o.instance_variable_get('@' + n); end
def pinta(texto)
  s = Sprite.new; s.bitmap = Bitmap.new(Graphics.respond_to?(:width) ? Graphics.width : 640, 480)
  s.bitmap.font.color = Color.new(255, 255, 255)
  texto.split("\n").each_with_index { |l, i| s.bitmap.draw_text(8, 40 + i * 32, 620, 32, l) }
  30.times { Graphics.update; Input.update }
  s.dispose
end
begin
  sis = load_data("Data/System.#{EXT}")
  anota('titulo', esc(v(sis, 'game_title') || 'XP'))
  party = Game_Party.new
  save = "Save%s1.#{EXT}" % (EXT == 'rxdata' || EXT == 'rvdata' ? '' : '0')
  if File.exist?(save)
    File.open(save, 'rb') { |f| 2.times { Marshal.load(f) }; party = Marshal.load(f) }
    anota('cargada', 'true')
  else
    caja = []
    suelta = lambda { unless caja.empty?; t = caja.join("\n"); anota('dialogo', esc(t)); pinta(t); caja = []; end }
    v(v(load_data("Data/Map001.#{EXT}"), 'events')[1], 'pages')[0].instance_variable_get('@list').each do |c|
      p = v(c, 'parameters')
      case v(c, 'code')
      when 101 then suelta.call; caja << p[0] if EXT == 'rxdata'
      when 401 then caja << p[0]
      when 125 then suelta.call; party.gold += p[2]
      when 102 then suelta.call; anota('opciones', '[' + p[0].map { |o| esc(o) }.join(',') + ']')
      else suelta.call
      end
    end
    File.open(save, 'wb') { |f| Marshal.dump([['', 0]], f); Marshal.dump(0, f); Marshal.dump(party, f) }
    anota('guardada', File.exist?(save).to_s)
  end
  obj = load_data("Data/Items.#{EXT}")[1]
  anota('estado', "{\"oro\":#{party.gold},\"objeto\":#{esc(v(obj, 'name'))}}")
  anota('listo', 'true')
rescue Exception => e
  anota('error', esc(e.message + ' ' + e.backtrace.to_a.first(3).join(' | '))) unless e.is_a?(SystemExit)
end
pinta(sis ? 'Listo' : 'Error') while true
RUBY
clases = ->(m) { m.constants.flat_map { |c| [m.const_get(c), *clases.(m.const_get(c))] } }
guion.sub!('%EXT%', EXT); guion.sub!('%CLASES%', clases.(RPG).map { |c| "class #{c}; end" }.join('; '))
FileUtils.mkdir_p(%w[Data Graphics Audio].map { |d| File.join(dir, d) })
datos.each { |n, o| File.binwrite(File.join(dir, 'Data', "#{n}.#{EXT}"), Marshal.dump(o)) }
File.binwrite(File.join(dir, 'Data', "Scripts.#{EXT}"), Marshal.dump([[1, 'Main'.b, Zlib::Deflate.deflate(guion.b)]]))
lib = { 'xp' => 'RGSS104E.dll', 'vx' => 'RGSS202E.dll', 'ace' => 'System\\RGSS301.dll' }[motor]
File.write(File.join(dir, 'Game.ini'), "[Game]\r\nLibrary=#{lib}\r\nScripts=Data\\Scripts.#{EXT}\r\nTitle=The Whispering Forest\r\n")
