# Hace las partidas y los datos de prueba con el Marshal de Ruby de verdad: ruby crear.rb
# Con un archivo como argumento, comprueba que Ruby lee esa partida cambiada por REX.
%w[Game_System Game_Party Game_Actors Game_Actor Game_Variables Game_Switches].each { |c| Object.const_set(c, Class.new) }
module RPG; %w[Actor Item Weapon Armor Skill Class System].each { |c| const_set(c, ::Class.new) }; end
class Table
  def initialize(d) = @d = d
  def _dump(_) = @d
  def self._load(s) = new(s)
end
def obj(clase, campos)
  o = clase.allocate
  campos.each { |k, v| o.instance_variable_set("@#{k}", v) }
  o
end
if ARGV[0]
  File.open(ARGV[0], "rb") do |f|
    Marshal.load(f)
    c = Marshal.load(f)
    v = ->(o, k) { o.instance_variable_get("@#{k}") }
    a = v[c[:actors], :data][1]
    p gold: v[c[:party], :gold], items: v[c[:party], :items], weapons: v[c[:party], :weapons], level: v[a, :level], exp: v[a, :exp], skills: v[a, :skills], plus: v[a, :param_plus],
      vars: v[c[:variables], :data], sw: v[c[:switches], :data], cola: v[c[:system], :cola].equal?(v[c[:system], :lista])
  end
  exit
end
Dir.chdir(__dir__)
lista = [1.5, "texto", 2**40]
actor = obj(Game_Actor, name: "Érica", level: 5, class_id: 1, exp: { 1 => 400 }, hp: 50, mp: 10, tp: 3.0, param_plus: [0] * 8, skills: [1], tabla: Table.new("abc"))
File.binwrite("Save01.rvdata2", Marshal.dump({ characters: [["Actor1", 0]], playtime_s: "00:01:02" }) + Marshal.dump({
  system: obj(Game_System, lista: lista, regla: /a+/),
  switches: obj(Game_Switches, data: [nil, true, nil]),
  variables: obj(Game_Variables, data: [nil, 70_000, 2.5, "hola", lista]),
  actors: obj(Game_Actors, data: [nil, actor]),
  party: obj(Game_Party, gold: 1234, actors: [1], items: { 1 => 3 }, weapons: {}, armors: Hash.new(0)),
}.tap { |h| h[:system].instance_variable_set(:@cola, lista) }))
xp = obj(Game_Actor, name: "Aluxes", level: 1, exp: 0, exp_list: [0, 0, 100, 300, 600], hp: 50, sp: 10, maxhp_plus: 0, skills: [1])
File.binwrite("Save1.rxdata", Marshal.dump([["a", 0]]) + Marshal.dump(99) + Marshal.dump(obj(Game_Actors, data: [nil, xp])) + Marshal.dump(obj(Game_Party, gold: 10, actors: [xp], items: {}, weapons: {}, armors: {})))
nombres = ->(c, *n) { [nil] + n.map { |x| obj(c, name: x) } }
datos = {
  "Actors" => nombres[RPG::Actor, "Eric"], "Items" => nombres[RPG::Item, "Poción", "Éter"], "Weapons" => nombres[RPG::Weapon, "Espada"], "Armors" => nombres[RPG::Armor, "Escudo"],
  "Skills" => nombres[RPG::Skill, "Fuego", "Hielo"], "Classes" => [nil, obj(RPG::Class, name: "Guerrero", exp_params: [30, 20, 30, 30])],
  "System" => obj(RPG::System, variables: [nil, "Días", "Afecto de Ana", "", "", "", "Karma"], switches: [nil, "Puerta abierta", "Jefe", "", "Final"]),
}
Dir.mkdir("Data") unless Dir.exist?("Data")
datos.each { |n, d| File.binwrite("Data/#{n}.rvdata2", Marshal.dump(d)) }
# Los mismos datos empaquetados como Game.rgss3a (versión 3).
u = ->(x) { [x & 0xffffffff].pack("V") }
k = 7 * 9 + 3
archivos = datos.map { |n, d| ["Data\\#{n}.rvdata2", Marshal.dump(d)] }
sitio = 12 + archivos.sum { |n, _| 16 + n.bytesize } + 16
cab, cuerpo = "".b, "".b
archivos.each_with_index do |(n, d), i|
  clave = 1000 + i
  cab << u[(sitio + cuerpo.bytesize) ^ k] << u[d.bytesize ^ k] << u[clave ^ k] << u[n.bytesize ^ k] << n.bytes.each_with_index.map { |b, j| b ^ ((k >> (8 * (j % 4))) & 255) }.pack("C*")
  d.bytes.each_slice(4) { |t| cuerpo << t.each_with_index.map { |b, j| b ^ ((clave >> (8 * j)) & 255) }.pack("C*"); clave = (clave * 7 + 3) & 0xffffffff }
end
File.binwrite("empaquetado/Game.rgss3a", "RGSSAD\0\x03".b + u[7] + cab + u[k] * 4 + cuerpo)
