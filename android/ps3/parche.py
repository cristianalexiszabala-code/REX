#!/usr/bin/env python3
"""«REX PS3»: los cambios de REX sobre ARMSX3 (GPL-2.0, https://github.com/ARMSX2/ARMSX3), que a su vez sale de RPCS3.

Uso: python3 parche.py <carpeta de ARMSX3>. Se cae si el código de arriba cambió y un trozo ya no encaja.

1. La puerta de trucos (PINE) de RPCS3 usa en Linux un archivo de /tmp, que en Android no existe: aquí
   escucha en 127.0.0.1:28012, solo dentro del celular, y viene encendida.
2. Órdenes nuevas: 0xE0 lee un bloque, 0xE1 dice qué memoria usa el juego, y 0x11/0x12 leen y cambian un
   ajuste (sección, clave y valor, como en ARMSX2) con el juego abierto.
3. App aparte (com.cazu.rex.ps3) que convive con ARMSX3 y enseña su carpeta para que REX ponga los ajustes.
Firmado: CAZU
"""
import re
import sys
from pathlib import Path

raiz = Path(sys.argv[1])


def cambiar(archivo, *pares):
    p = raiz / archivo
    t = p.read_text(encoding="utf-8")
    for viejo, nuevo in pares:
        if t.count(viejo) != 1:
            sys.exit(f"{archivo}: «{viejo[:60]}» aparece {t.count(viejo)} veces; el parche ya no encaja")
        t = t.replace(viejo, nuevo)
    p.write_text(t, encoding="utf-8")
    print("bien:", archivo)


TCP = """#elif defined(__ANDROID__)
			// REX: Android no tiene /tmp y no deja compartir archivos entre apps.
			m_sock = socket(AF_INET, SOCK_STREAM | SOCK_CLOEXEC, 0);
			if (m_sock < 0)
			{
				Impl::error("IPC: Cannot open socket! Shutting down...");
				return;
			}
			const int rex_reuse = 1;
			setsockopt(m_sock, SOL_SOCKET, SO_REUSEADDR, &rex_reuse, sizeof(rex_reuse));
			struct sockaddr_in rex_server {};
			rex_server.sin_family = AF_INET;
			rex_server.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
			rex_server.sin_port = htons(static_cast<u16>(Impl::get_port()));
			if (bind(m_sock, reinterpret_cast<struct sockaddr*>(&rex_server), sizeof(rex_server)))
			{
				Impl::error("IPC: Error while binding to socket! Shutting down...");
				return;
			}
#else
			char* runtime_dir = nullptr;"""

BLOQUE = """				case MsgRexBlock:
				{
					// dirección u32, tamaño u32 -> los bytes tal como están; lo que no exista va en ceros.
					if (!SafetyChecks(buf_cnt, 8, ret_cnt, 0, buf_size))
						return error();
					const u32 a = FromArray<u32>(&buf[buf_cnt], 0);
					const u32 n = FromArray<u32>(&buf[buf_cnt], 4);
					buf_cnt += 8;
					if (n > MAX_IPC_RETURN_SIZE || !SafetyChecks(buf_cnt, 0, ret_cnt, n, buf_size) || a + u64{n} > 0x1'0000'0000)
						return error();
					Impl::read_block(a, &ret_buffer[ret_cnt], n);
					ret_cnt += n;
					break;
				}
				case MsgRexMap:
				{
					// -> cantidad u32 y, por cada zona que el juego puede escribir, inicio u32 y tamaño u32.
					if (!SafetyChecks(buf_cnt, 0, ret_cnt, 4 + 512 * 8, buf_size))
						return error();
					const usz donde = ret_cnt;
					ret_cnt += 4;
					u32 cuantas = 0;
					Impl::for_each_area([&](u32 inicio, u32 largo)
					{
						if (cuantas >= 512)
							return;
						ToArray(ret_buffer, inicio, ret_cnt);
						ToArray(ret_buffer, largo, ret_cnt + 4);
						ret_cnt += 8;
						cuantas++;
					});
					ToArray(ret_buffer, cuantas, donde);
					break;
				}
				case MsgRexGet:
				case MsgRexSet:
				{
					// Textos: largo u32 y los bytes. -> el ajuste en JSON, como queda.
					std::string textos[3];
					for (int i = 0; i < (command == MsgRexSet ? 3 : 2); i++)
					{
						if (!SafetyChecks(buf_cnt, 4, ret_cnt, 0, buf_size))
							return error();
						const u32 n = FromArray<u32>(&buf[buf_cnt], 0);
						buf_cnt += 4;
						if (n > 4096 || !SafetyChecks(buf_cnt, n, ret_cnt, 0, buf_size))
							return error();
						textos[i].assign(&buf[buf_cnt], n);
						buf_cnt += n;
					}
					const std::string cual = textos[0] + "@@" + textos[1];
					if (command == MsgRexSet)
						Impl::set_setting(cual, textos[2]);
					if (!write_string(Impl::get_setting(cual)))
						return error();
					break;
				}
				case MsgVersion:
				{"""

cambiar(
    "3rdparty/pine/pine_server.h",
    ("#include <poll.h>\n", "#include <poll.h>\n#ifdef __ANDROID__\n#include <netinet/in.h>\n#endif\n"),
    ("			MsgUnimplemented = 0xFF ", "			MsgRexBlock = 0xE0,     /**< REX: read a block. */\n			MsgRexMap = 0xE1,       /**< REX: list writable areas. */\n			MsgRexGet = 0x11,       /**< REX: read a setting. */\n			MsgRexSet = 0x12,       /**< REX: change a setting. */\n			MsgUnimplemented = 0xFF "),
    ("				case MsgVersion:\n				{", BLOQUE),
    ("#else\n			char* runtime_dir = nullptr;", TCP),
)

cambiar("rpcs3/Emu/IPC_socket.h", ("		static int get_port();\n", """		static void read_block(u32 addr, char* out, u32 size);
		static std::string get_setting(const std::string& path);
		static void set_setting(const std::string& path, const std::string& value);

		// Zonas seguidas que existen y se pueden escribir.
		template <typename F>
		static void for_each_area(F&& f)
		{
			u32 inicio = 0, largo = 0;
			// Por encima de 0xD0000000 solo hay pilas y registros del procesador.
			for (u32 a = 0; a < 0xD0000000; a += 4096)
			{
				if (vm::check_addr(a, vm::page_readable | vm::page_writable))
				{
					if (!largo)
						inicio = a;
					largo += 4096;
				}
				else if (largo)
				{
					f(inicio, largo);
					largo = 0;
				}
			}
			if (largo)
				f(inicio, largo);
		}

		static int get_port();
"""))

cambiar("rpcs3/Emu/IPC_socket.cpp", ("namespace IPC_socket\n{\n", """// Los ajustes de ARMSX3 (android/src/armsx3-core.cpp).
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
extern "C" std::string _armsx3_settingsGet(std::string_view path);
extern "C" bool _armsx3_settingsSet(std::string_view path, std::string_view valueString);
#pragma clang diagnostic pop

namespace IPC_socket
{
"""), ("	int IPC_impl::get_port()\n", """	std::string IPC_impl::get_setting(const std::string& path)
	{
		return _armsx3_settingsGet(path);
	}

	void IPC_impl::set_setting(const std::string& path, const std::string& value)
	{
		_armsx3_settingsSet(path, value);
	}

	void IPC_impl::read_block(u32 addr, char* out, u32 size)
	{
		for (u32 hecho = 0; hecho < size;)
		{
			const u32 a = addr + hecho;
			const u32 n = std::min<u32>(size - hecho, 4096 - a % 4096);
			if (vm::check_addr(a))
				std::memcpy(out + hecho, vm::base(a), n);
			else
				std::memset(out + hecho, 0, n);
			hecho += n;
		}
	}

	int IPC_impl::get_port()
"""))

cambiar("rpcs3/Emu/IPC_config.h", ('"IPC Server enabled", false', '"IPC Server enabled", true'))

cambiar(
    "android/armsx3-ui/app/build.gradle.kts",
    ('applicationId = "com.armsx3.play"', 'applicationId = "com.cazu.rex.ps3"'),
)

p = raiz / "android/armsx3-ui/app/src/main/res/values/strings.xml"
t, n = re.subn(r'(<string name="app_name"[^>]*>)[^<]*', r"\1REX PS3", p.read_text(encoding="utf-8"))
if n != 1:
    sys.exit("strings.xml: no encontré el nombre de la app")
p.write_text(t, encoding="utf-8")
print("bien: nombre")
