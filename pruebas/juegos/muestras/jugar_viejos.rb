# Corre el guion del propio juego (Data/Scripts.*) sin ventana, con el Ruby de este equipo.
# Sirve cuando no hay mkxp-z: comprueba que Ruby lee los datos traducidos y la partida cambiada.
# Uso: ruby jugar_viejos.rb <carpeta del juego>. CAZU
require 'zlib'
Dir.chdir(ARGV[0])
class Table; def self._load(_) = allocate; end
class Color; def initialize(*) = nil; def self._load(_) = allocate; end
class Tone; def self._load(_) = allocate; end
class Bitmap; def initialize(*) = nil; def font = self; def color=(_); end; def draw_text(*) = nil; end
class Sprite; attr_accessor :bitmap; def dispose = nil; end
module Input; def self.update = nil; end
module Graphics; def self.update = (exit if File.exist?('testigo.jsonl') && File.read('testigo.jsonl') =~ /"que":"(listo|error)"/); end
def load_data(f) = File.open(f, 'rb') { |h| Marshal.load(h) }
nombre, codigo = Marshal.load(File.binread(Dir['Data/Scripts.*'].first)).first.last(2)
eval Zlib::Inflate.inflate(codigo).force_encoding('UTF-8'), TOPLEVEL_BINDING, nombre
