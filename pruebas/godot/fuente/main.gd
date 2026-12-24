extends Control
var t := 0.0
var fase := 0
const FRASES = ["The door is locked.", "You need the old key."]
func _ready():
	$Suelto.append_text("A strange noise comes from below")
	$Objeto.text = "You found %s!" % "Sword"
func _process(d):
	t += d
	if fase == 0 and t > 2.5:
		fase = 1
		$Vida.text = "HP: 35"
		$Titulo.text = FRASES[0]
		$Titulo.visible_characters = FRASES[0].length()
	elif fase == 1 and t > 5.0:
		for n in get_children():
			print(n.name, " | ", n.text, " | ", n.get_parsed_text() if n is RichTextLabel else n.atr(n.text), " | ", n.get("visible_characters"))
		get_tree().quit()
