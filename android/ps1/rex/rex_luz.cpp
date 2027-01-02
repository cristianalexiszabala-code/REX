// REX: luz con rayos en PS1. El motor dibuja sin la gráfica y la consola nunca supo de profundidad: aquí se apunta a qué
// distancia estaba cada punto que calcula el GTE, se busca al llegar cada triángulo al dibujante y, ya hecha la imagen, REX
// llama a retro_rex_luz con su OpenGL puesto. Lo plano que va encima del 3D (marcadores, menús) no se toca: queda marcado
// punto por punto, leyendo los huecos de sus texturas. Los rayos son los de PSREX y PS2REX (android/luz).
// Apuntar la profundidad de los puntos es idea de PGXP (iCatButler); el código es nuestro. Firmado: CAZU
#include "rex_luz.h"
#include "RexGL.h"
#if defined(ANDROID) || defined(__ANDROID__)
#define GLES_COMPATIBILITY
#endif
#include <array>
#include <memory>
#include "RexLuzGL.h"

int rexOn;
static int niveles[3];

namespace {
struct Punto { int32_t sxy; float x, y, sz; uint32_t id, antes, turno; float h; };
enum { PUNTOS = 32768, CABEZAS = 16384 };
Punto puntos[PUNTOS];
uint32_t cabezas[CABEZAS], turno = 1;
inline uint32_t mezcla(uint32_t a) { a ^= a >> 15; a *= 0x2C1B3C6D; a ^= a >> 12; return a; }

enum { TEXTURA = 1, VIDRIO = 2, MUNDO = 4, CRUDA = 8 };
struct Dibujo
{
	int16_t x[4], y[4];
	uint8_t u[4], v[4];
	float fx[4], fy[4], sz[4];  // Dónde cae de verdad, con decimales, y a qué distancia.
	uint32_t id, color, pagina, ventana, corte0, corte1;  // pagina: la textura y su paleta.
	float h;
	uint8_t n, modo;
};
struct Escena { int x0 = 0, y0 = 0, x1 = -1, y1 = -1; bool vieja = false, mundo = false; uint32_t uso = 0, limpia = 0; int seguidas = 0; std::vector<Dibujo> d; };
std::array<Escena, 6> escenas;
uint32_t reloj;
struct { const uint16_t* vram; int de_x, de_y, x, y, w, h, ancho, alto; } ve;

bool junta(const Escena& e, int x0, int y0, int x1, int y1) { return e.x0 <= x1 && x0 <= e.x1 && e.y0 <= y1 && y0 <= e.y1; }

Escena& escena(const uint32_t* r)
{
	const int x0 = r[3] & 1023, y0 = r[3] >> 10 & 511, x1 = std::max(x0, (int)(r[4] & 1023)), y1 = std::max(y0, (int)(r[4] >> 10 & 511));
	Escena* libre = &escenas[0];
	for(Escena& e : escenas)
	{
		if(e.x1 >= 0 && junta(e, x0, y0, x1, y1))
		{
			if(e.vieja) { e.d.clear(); e.vieja = e.mundo = false; e.x0 = x0; e.y0 = y0; e.x1 = x1; e.y1 = y1; }
			e.x0 = std::min(e.x0, x0); e.y0 = std::min(e.y0, y0); e.x1 = std::max(e.x1, x1); e.y1 = std::max(e.y1, y1);
			e.uso = reloj;
			return e;
		}
		if(e.uso < libre->uso) libre = &e;
	}
	*libre = Escena();
	libre->x0 = x0; libre->y0 = y0; libre->x1 = x1; libre->y1 = y1; libre->uso = reloj;
	return *libre;
}

// Los puntos del GTE de los que salió este triángulo: los de un mismo objeto se calculan seguidos.
bool distancias(Dibujo& d, const int32_t* xy)
{
	const Punto* cual[4][6]; int cuantos[4] = {}, hay = 0;
	for(int i = 0; i < d.n; i++)
	{
		const int32_t k = xy[i] & 0x07FF07FF;
		uint32_t t = cabezas[mezcla(k) & (CABEZAS - 1)];
		for(int paso = 0; paso < 32 && t && turno - t < PUNTOS && cuantos[i] < 6; paso++)
		{
			const Punto& p = puntos[t & (PUNTOS - 1)];
			if(p.turno != t) break;
			if(p.sxy == k) cual[i][cuantos[i]++] = &p;
			t = p.antes;
		}
		hay += cuantos[i] > 0;
	}
	if(hay < d.n - 1) return false;
	const Punto* mejor[4] = {}; uint32_t corto = ~0u;
	for(int i = 0; i < 2; i++)
		for(int c = 0; c < cuantos[i]; c++)
		{
			const uint32_t t = cual[i][c]->turno; uint32_t bajo = t, alto = t; const Punto* este[4] = {};
			for(int j = 0; j < d.n; j++)
			{
				uint32_t cerca = ~0u;
				for(int k = 0; k < cuantos[j]; k++)
				{
					const uint32_t o = cual[j][k]->turno, lejos = o > t ? o - t : t - o;
					if(lejos < cerca) { cerca = lejos; este[j] = cual[j][k]; }
				}
				if(este[j]) { bajo = std::min(bajo, este[j]->turno); alto = std::max(alto, este[j]->turno); }
			}
			if(alto - bajo < corto) { corto = alto - bajo; for(int j = 0; j < 4; j++) mejor[j] = este[j]; }
		}
	if(corto > 3000) return false;
	float suma = 0; d.id = 0;
	for(int i = 0; i < d.n; i++) if(mejor[i]) { suma += mejor[i]->sz; d.h = mejor[i]->h; }
	for(int i = 0; i < d.n; i++)
	{
		const Punto* p = mejor[i];
		d.sz[i] = p ? p->sz : suma / hay;
		d.fx[i] = p ? p->x - (float)((int32_t)((uint32_t)xy[i] << 21) >> 21) : 0;  // Por ahora, lo que le falta al entero.
		d.fy[i] = p ? p->y - (float)((int32_t)((uint32_t)xy[i] << 5) >> 21) : 0;
		if(!(std::fabs(d.fx[i]) <= 1.01f && std::fabs(d.fy[i]) <= 1.01f)) d.fx[i] = d.fy[i] = 0;
		d.id = mezcla(d.id * 31 + (p ? p->id : 7));
	}
	return true;
}

class Luz : public RexLuzGL
{
public:
	bool Pon(GLuint color, int w, int h)
	{
		rays = niveles[0]; mirror = niveles[1]; detail = niveles[2];
		const int doble = ve.ancho > 0 ? std::max(1, w / ve.ancho) : 1;
		const float kx = (float)w / std::max(1, ve.ancho), ky = (float)h / std::max(1, ve.alto);
		if(ve.w < 64 || ve.h < 64 || w / kx < 64) return false;
		NewFrame();
		vertices_.clear(); cortes_.clear();
		std::unordered_map<int, int> focos;
		const float s = (float)doble;
		for(Escena& e : escenas)
		{
			if(e.x1 < 0 || !e.mundo || !junta(e, ve.de_x, ve.de_y, ve.de_x + ve.w - 1, ve.de_y + ve.h - 1)) continue;
			bool empezo = false;
			for(const Dibujo& d : e.d) Uno(d, empezo, kx, ky, s, focos);
		}
		if(Count() < 20) return false;
		int foco = 0, votos = 0;
		for(auto& f : focos) if(f.second > votos) { votos = f.second; foco = f.first; }
		if(foco < 1) return false;
		Known(4294967296.0 * CERCA, 0, ve.ancho * 0.5f / foco, ve.alto * 0.5f / foco);

		if(!fbo_) { glGenFramebuffers(1, &fbo_); glGenFramebuffers(1, &suya_); glGenVertexArrays(1, &vertice_); glGenBuffers(1, &datos_); }
		if(!sondea_)
		{
			sondea_ = Program("", Vertices(), Huecos());
			 vuelve_ = Program("uniform sampler2D tex;\nuniform sampler2D prof;\nin vec2 v_texcoord;\nout vec4 c;\nvoid main() {\n  ivec2 p = ivec2(gl_FragCoord.xy);\n  p.y = textureSize(tex, 0).y - 1 - p.y;\n  if (texelFetch(prof, p, 0).r >= 1.0) discard;\n  c = vec4(texelFetch(tex, p, 0).rgb, 1.0);\n}\n");
			if(!sondea_ || !vuelve_) return false;
		}
		Target(imagen_, w, h, GL_RGBA8, true);
		glDisable(GL_SCISSOR_TEST); glDisable(GL_BLEND); glDisable(GL_CULL_FACE); glDisable(GL_DEPTH_TEST);
		glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE);
		// REX guarda la imagen de abajo hacia arriba; los rayos la quieren como la consola.
		glBindFramebuffer(GL_FRAMEBUFFER, suya_);
		glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, color, 0);
		glBindFramebuffer(GL_DRAW_FRAMEBUFFER, imagen_.fbo);
		glBlitFramebuffer(0, 0, w, h, 0, h, w, 0, GL_COLOR_BUFFER_BIT, GL_NEAREST);
		Sondea(w, h);

		world.color = imagen_.color; world.depth = imagen_.depth;
		world.x = world.y = 0; world.w = w / s; world.h = h / s; world.scale = s;
		Light();

		glBindFramebuffer(GL_FRAMEBUFFER, suya_);
		glViewport(0, 0, w, h);
		glUseProgram(vuelve_);
		glBindVertexArray(vertice_);
		glActiveTexture(GL_TEXTURE0); glBindTexture(GL_TEXTURE_2D, imagen_.color); Filter(GL_NEAREST);
		glActiveTexture(GL_TEXTURE0 + 1); glBindTexture(GL_TEXTURE_2D, imagen_.depth); Filter(GL_NEAREST);
		glUniform1i(glGetUniformLocation(vuelve_, "tex"), 0); glUniform1i(glGetUniformLocation(vuelve_, "prof"), 1);
		glDrawArrays(GL_TRIANGLES, 0, 3);
		glBindVertexArray(0);
		return true;
	}

private:
	static constexpr float CERCA = 32;  // Más cerca que esto no se distingue.
	struct Vertice { float x, y, z, u, v; uint32_t pagina, ventana, modo; };
	struct Corte { uint32_t a, b; int desde; };

	// El color de un punto de textura, como lo lee la consola. 0 = hueco.
	static uint16_t Lee(uint32_t pagina, uint32_t ventana, int u, int v)
	{
		u = (u & ~((ventana & 31) * 8)) | ((ventana >> 10 & 31) & (ventana & 31)) * 8;
		v = (v & ~((ventana >> 5 & 31) * 8)) | ((ventana >> 15 & 31) & (ventana >> 5 & 31)) * 8;
		const int px = (pagina & 15) * 64, py = (pagina >> 4 & 1) * 256 + v, tipo = pagina >> 7 & 3, cx = (pagina >> 16 & 63) * 16, cy = pagina >> 22 & 511;
		const auto en = [](int x, int y) { return ve.vram[(y & 511) * 1024 + (x & 1023)]; };
		if(tipo == 0) return en(cx + (en(px + u / 4, py) >> (u & 3) * 4 & 15), cy);
		if(tipo == 1) return en(cx + (en(px + u / 2, py) >> (u & 1) * 8 & 255), cy);
		return en(px + u, py);
	}

	// El pedazo de la textura que usa, en 32x32.
	int Pedazo(const Dibujo& d, int& tu, int& tv, int& lado)
	{
		int u0 = 255, u1 = 0, v0 = 255, v1 = 0;
		for(int i = 0; i < d.n; i++) { u0 = std::min<int>(u0, d.u[i]); u1 = std::max<int>(u1, d.u[i]); v0 = std::min<int>(v0, d.v[i]); v1 = std::max<int>(v1, d.v[i]); }
		// El borde de arriba no se alcanza a pintar: 64 es el final de un pedazo de 64, no el comienzo de otro.
		if(u1 > u0) u1--;
		if(v1 > v0) v1--;
		for(lado = 32; lado < 256 && (u0 / lado != u1 / lado || v0 / lado != v1 / lado); lado *= 2) {}
		tu = u0 / lado * lado; tv = v0 / lado * lado;
		uint64_t clave = ((uint64_t)d.pagina << 32 | d.ventana) * 0x9E3779B97F4A7C15ULL ^ (uint64_t)(tu << 16 | tv << 8 | lado / 32);
		for(int i = 0; i < 12; i++) { clave = (clave ^ Lee(d.pagina, d.ventana, tu + (i * 37 + 5) % lado, tv + (i * 23 + 3) % lado)) * 0x9E3779B97F4A7C15ULL; clave ^= clave >> 29; }
		auto it = Smalls().find(clave);
		if(it == Smalls().end())
		{
			Small& t = Smalls()[clave];
			for(int i = 0; i < SMALL * SMALL; i++)
			{
				uint32_t c[3] = {}, llenos = 0; const int paso = lado / 32, lados = std::min(paso, 2);
				for(int k = 0; k < lados * lados; k++)
				{
					const uint16_t p = Lee(d.pagina, d.ventana, tu + i % 32 * paso + k % lados * paso / lados, tv + i / 32 * paso + k / lados * paso / lados);
					if(!p) continue;
					llenos++;
					for(int j = 0; j < 3; j++) c[j] += (p >> j * 5 & 31) * 255 / 31;
				}
				const float rgb = llenos ? (float)(c[0] / llenos | c[1] / llenos << 8 | c[2] / llenos << 16) : 0.0f;
				const bool hueco = llenos * 2 < (uint32_t)(lados * lados);
				t.texels[i] = hueco ? -rgb - 1.0f : rgb;
				t.holes += hueco;
			}
			it = Smalls().find(clave);
		}
		const int cual = Use(it->second);
		return it->second.holes > SMALL * SMALL / 50 ? -2 - cual : cual;
	}

	void Uno(const Dibujo& d, bool& empezo, float kx, float ky, float s, std::unordered_map<int, int>& focos)
	{
		const bool mundo = d.modo & MUNDO;
		if(mundo && (d.modo & VIDRIO) && !(d.modo & TEXTURA)) return;
		if(!mundo && (d.modo & VIDRIO) && !(d.modo & TEXTURA)) return;
		if(cortes_.empty() || cortes_.back().a != d.corte0 || cortes_.back().b != d.corte1) cortes_.push_back({d.corte0, d.corte1, (int)vertices_.size()});
		Vertice t[4];
		for(int i = 0; i < d.n; i++)
		{
			// Lo plano de antes del 3D es el fondo: queda infinitamente lejos. Lo de después, encima: no se toca.
			const float z = mundo ? std::min(0.97f, CERCA / std::max(d.sz[i], 1.0f)) : empezo ? 1.0f : 0.0f;
			t[i] = {(d.x[i] + d.fx[i] - ve.de_x + ve.x) * kx, (d.y[i] + d.fy[i] - ve.de_y + ve.y) * ky, z, (float)d.u[i], (float)d.v[i], d.pagina, d.ventana, d.modo};
		}
		for(int k = 0; k + 2 < d.n; k++) for(int i = 0; i < 3; i++) vertices_.push_back(t[k + i]);
		if(!mundo) return;
		empezo = true;
		if(d.modo & VIDRIO) return;
		focos[(int)d.h]++;
		int pedazo = -1, tu = 0, tv = 0, lado = 256, seña = 2;
		if(d.modo & TEXTURA)
		{
			seña |= 4;
			pedazo = Pedazo(d, tu, tv, lado);
			if(pedazo < -1) { pedazo = -2 - pedazo; seña |= 1; if(pedazo < 0) return; }
		}
		RexPunto p[4];
		for(int i = 0; i < d.n; i++)
		{
			const float q = 1 / std::max(d.sz[i], CERCA / 0.97f);
			p[i] = {t[i].x / s, t[i].y / s, (uint32_t)(CERCA * q * 4294967296.0), d.modo & CRUDA ? 0x808080 : d.color, (d.u[i] - tu) * q / lado, (d.v[i] - tv) * q / lado, q};
		}
		for(int k = 0; k + 2 < d.n; k++) Add(p + k, 3, pedazo, seña, (uint64_t)d.id << 8 | k | 1);
	}

	static const char* Vertices()
	{
		return "layout(location = 0) in vec3 p;\nlayout(location = 1) in vec2 uv;\nlayout(location = 2) in uvec3 que;\nuniform vec4 tam;\nout vec2 t;\nflat out uvec3 q;\n"
		       "void main() {\n  t = uv;\n  q = que;\n  gl_Position = vec4(p.xy * tam.xy - 1.0, p.z * 2.0 - 1.0, 1.0);\n}\n";
	}
	static const char* Huecos()
	{
		return "precision highp usampler2D;\nuniform usampler2D vram;\nin vec2 t;\nflat in uvec3 q;\nuint en(uint x, uint y) { return texelFetch(vram, ivec2(int(x & 1023u), int(y & 511u)), 0).r; }\n"
		       "void main() {\n  if ((q.z & 1u) != 0u) {\n    uvec2 m = uvec2(q.y & 31u, (q.y >> 5) & 31u), o = uvec2((q.y >> 10) & 31u, (q.y >> 15) & 31u);\n"
		       "    uvec2 u = (uvec2(ivec2(floor(t))) & 255u & ~(m * 8u)) | ((o & m) * 8u);\n    uint px = (q.x & 15u) * 64u, py = ((q.x >> 4) & 1u) * 256u + u.y, tipo = (q.x >> 7) & 3u, cx = ((q.x >> 16) & 63u) * 16u, cy = (q.x >> 22) & 511u, c;\n"
		       "    if (tipo == 0u) c = en(cx + ((en(px + u.x / 4u, py) >> ((u.x & 3u) * 4u)) & 15u), cy);\n    else if (tipo == 1u) c = en(cx + ((en(px + u.x / 2u, py) >> ((u.x & 1u) * 8u)) & 255u), cy);\n    else c = en(px + u.x, py);\n"
		       "    if (c == 0u || ((q.z & 2u) != 0u && (c & 0x8000u) != 0u)) discard;\n  }\n}\n";
	}
	// La profundidad que la consola nunca tuvo: los mismos dibujos en el mismo orden, el último encima.
	void Sondea(int w, int h)
	{
		glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
		glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
		glActiveTexture(GL_TEXTURE0);
		if(!vram_)
		{
			glGenTextures(1, &vram_); glBindTexture(GL_TEXTURE_2D, vram_);
			glTexImage2D(GL_TEXTURE_2D, 0, GL_R16UI, 1024, 512, 0, GL_RED_INTEGER, GL_UNSIGNED_SHORT, nullptr);
		}
		glBindTexture(GL_TEXTURE_2D, vram_); Filter(GL_NEAREST);
		glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 1024, 512, GL_RED_INTEGER, GL_UNSIGNED_SHORT, ve.vram);
		glBindFramebuffer(GL_FRAMEBUFFER, imagen_.fbo);
		glViewport(0, 0, w, h);
		glColorMask(GL_FALSE, GL_FALSE, GL_FALSE, GL_FALSE);
		glEnable(GL_DEPTH_TEST); glDepthFunc(GL_ALWAYS); glDepthMask(GL_TRUE);
		glUseProgram(limpia_ ? limpia_ : (limpia_ = Program("void main() { gl_FragDepth = 0.0; }\n")));
		glBindVertexArray(vertice_);
		glBindBuffer(GL_ARRAY_BUFFER, 0);
		glDrawArrays(GL_TRIANGLES, 0, 3);
		glUseProgram(sondea_);
		const float tam[4] = {2.0f / w, 2.0f / h, 0, 0};
		glUniform4fv(glGetUniformLocation(sondea_, "tam"), 1, tam); glUniform1i(glGetUniformLocation(sondea_, "vram"), 0);
		glBindBuffer(GL_ARRAY_BUFFER, datos_);
		glBufferData(GL_ARRAY_BUFFER, vertices_.size() * sizeof(Vertice), vertices_.data(), GL_STREAM_DRAW);
		if(!listo_) { glGenVertexArrays(1, &listo_); }
		glBindVertexArray(listo_);
		for(int i = 0; i < 3; i++) glEnableVertexAttribArray(i);
		glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, sizeof(Vertice), (void*)0);
		glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, sizeof(Vertice), (void*)12);
		glVertexAttribIPointer(2, 3, GL_UNSIGNED_INT, sizeof(Vertice), (void*)20);
		glEnable(GL_SCISSOR_TEST);
		const float kx = (float)w / ve.ancho, ky = (float)h / ve.alto;
		for(size_t i = 0; i < cortes_.size(); i++)
		{
			const Corte& c = cortes_[i];
			const int hasta = i + 1 < cortes_.size() ? cortes_[i + 1].desde : (int)vertices_.size();
			const int x0 = std::max<int>(c.a & 1023, ve.de_x), y0 = std::max<int>(c.a >> 10 & 511, ve.de_y), x1 = std::min<int>((c.b & 1023) + 1, ve.de_x + ve.w), y1 = std::min<int>((c.b >> 10 & 511) + 1, ve.de_y + ve.h);
			if(hasta <= c.desde || x1 <= x0 || y1 <= y0) continue;
			glScissor((int)((x0 - ve.de_x + ve.x) * kx), (int)((y0 - ve.de_y + ve.y) * ky), (int)((x1 - x0) * kx), (int)((y1 - y0) * ky));
			glDrawArrays(GL_TRIANGLES, c.desde, hasta - c.desde);
		}
		glDisable(GL_SCISSOR_TEST); glDisable(GL_DEPTH_TEST);
		glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE);
		glBindBuffer(GL_ARRAY_BUFFER, 0);
		glBindVertexArray(0);
	}

	std::vector<Vertice> vertices_;
	std::vector<Corte> cortes_;
	Image imagen_;
	GLuint fbo_ = 0, suya_ = 0, vertice_ = 0, listo_ = 0, datos_ = 0, vram_ = 0, sondea_ = 0, vuelve_ = 0, limpia_ = 0;
};
std::unique_ptr<Luz> luz;
void* contexto;
}

extern "C" void rexGte(const rex_punto* p, int32_t sxy, int32_t ofx, int32_t ofy, uint16_t h)
{
	const int32_t k = sxy & 0x07FF07FF;
	uint32_t& c = cabezas[mezcla(k) & (CABEZAS - 1)];
	const float z = p->sz ? p->sz : 1.0f, f = h / z;
	puntos[turno & (PUNTOS - 1)] = {k, ofx / 65536.0f + p->ir1 * f, ofy / 65536.0f + p->ir2 * f, z, mezcla(p->v01 ^ mezcla(p->v2 & 0xFFFF)), c, turno, (float)h};
	c = turno;
	if(++turno == 0) { turno = 1; std::memset(cabezas, 0, sizeof(cabezas)); }
}

extern "C" void rexDibujos(const uint32_t* l, int cuantas, const uint32_t* de)
{
	uint32_t r[8];
	std::memcpy(r, de, sizeof(r));
	for(int i = 0; i < cuantas;)
	{
		const uint32_t a = l[i], cmd = a >> 24;
		int largo = 1;
		if(cmd >= 0xE0 && cmd < 0xE8) r[cmd & 7] = a;
		else if(cmd == 2)
		{
			largo = 3;
			if(i + 3 > cuantas) return;
			const int x = l[i + 1] & 0x3F0, y = l[i + 1] >> 16 & 511, w = ((l[i + 2] & 0x3FF) + 15) & ~15, h = l[i + 2] >> 16 & 511;
			for(Escena& e : escenas)
				if(e.x1 >= 0 && junta(e, x, y, x + w - 1, y + h - 1) && (std::min(x + w - 1, e.x1) - std::max(x, e.x0)) * 4 > (e.x1 - e.x0) * 3 && (std::min(y + h - 1, e.y1) - std::max(y, e.y0)) * 4 > (e.y1 - e.y0) * 3)
				{ e.d.clear(); e.mundo = e.vieja = false; e.limpia = reloj; }
		}
		else if(cmd >= 0x20 && cmd < 0x40)
		{
			const bool cuatro = cmd & 8, tex = cmd & 4, suave = cmd & 16;
			const int n = cuatro ? 4 : 3, paso = 1 + tex + suave;
			largo = 1 + n * (1 + tex) + (suave ? n - 1 : 0);
			if(i + largo > cuantas) return;
			Dibujo d{};
			int32_t xy[4];
			d.n = n;
			d.modo = (tex ? TEXTURA : 0) | (cmd & 2 ? VIDRIO : 0) | (tex && (cmd & 1) ? CRUDA : 0);
			const int ox = (int32_t)(r[5] << 21) >> 21, oy = (int32_t)(r[5] << 10) >> 21;
			uint32_t suma[3] = {};
			for(int k = 0; k < n; k++)
			{
				const uint32_t* v = l + i + 1 + k * paso;
				xy[k] = v[0];
				d.x[k] = ((int32_t)(v[0] << 21) >> 21) + ox; d.y[k] = ((int32_t)(v[0] << 5) >> 21) + oy;
				if(tex) { d.u[k] = v[1]; d.v[k] = v[1] >> 8; }
				const uint32_t c = suave ? l[i + k * paso] : a;
				for(int j = 0; j < 3; j++) suma[j] += c >> j * 8 & 255;
			}
			d.color = suma[0] / n | suma[1] / n << 8 | suma[2] / n << 16;
			if(tex) { r[1] = (r[1] & ~0x1FFu) | (l[i + 2 + paso] >> 16 & 0x1FF); d.pagina = (l[i + 2 + paso] >> 16 & 0x1FF) | (l[i + 2] >> 16) << 16; }
			d.ventana = r[2] & 0xFFFFF; d.corte0 = r[3] & 0x7FFFF; d.corte1 = r[4] & 0x7FFFF;
			const auto x = std::minmax_element(d.x, d.x + n), y = std::minmax_element(d.y, d.y + n);
			if(*x.second - *x.first < 1024 && *y.second - *y.first < 512)
			{
				if(distancias(d, xy)) d.modo |= MUNDO;
				Escena& e = escena(r);
				e.mundo = e.mundo || (d.modo & MUNDO);
				if(e.d.size() < 30000) e.d.push_back(d);
			}
		}
		else if(cmd >= 0x40 && cmd < 0x60)
		{
			const int paso = cmd & 16 ? 2 : 1;
			largo = 2 + paso;
			if(cmd & 8) { while(i + largo < cuantas && (l[i + largo] & 0xF000F000) != 0x50005000) largo += paso; largo++; }
		}
		else if(cmd >= 0x60 && cmd < 0x80)
		{
			const bool tex = cmd & 4; const int t = cmd >> 3 & 3;
			largo = 2 + tex + (t == 0);
			if(i + largo > cuantas) return;
			int w = t == 1 ? 1 : t == 2 ? 8 : 16, h = w;
			if(t == 0) { w = l[i + 2 + tex] & 1023; h = l[i + 2 + tex] >> 16 & 511; }
			const int ox = (int32_t)(r[5] << 21) >> 21, oy = (int32_t)(r[5] << 10) >> 21;
			const int x = ((int32_t)(l[i + 1] << 21) >> 21) + ox, y = ((int32_t)(l[i + 1] << 5) >> 21) + oy;
			// De a pedazos: la textura de un cuadro da la vuelta a los 256.
			const int u = tex ? l[i + 2] & 255 : 0, v = tex ? l[i + 2] >> 8 & 255 : 0;
			Escena& e = escena(r);
			for(int b = 0; b < h;)
			{
				const int hh = std::min(h - b, 255 - ((v + b) & 255) > 0 ? 255 - ((v + b) & 255) : 1);
				for(int c = 0; c < w;)
				{
					const int ww = std::min(w - c, 255 - ((u + c) & 255) > 0 ? 255 - ((u + c) & 255) : 1);
					Dibujo d{};
					d.n = 4; d.modo = (tex ? TEXTURA : 0) | (cmd & 2 ? VIDRIO : 0);
					d.pagina = (r[1] & 0x1FF) | (tex ? l[i + 2] >> 16 << 16 : 0);
					d.ventana = r[2] & 0xFFFFF; d.corte0 = r[3] & 0x7FFFF; d.corte1 = r[4] & 0x7FFFF;
					for(int k = 0; k < 4; k++)
					{
						d.x[k] = x + c + (k & 1 ? ww : 0); d.y[k] = y + b + (k & 2 ? hh : 0);
						d.u[k] = ((u + c) & 255) + (k & 1 ? ww : 0); d.v[k] = ((v + b) & 255) + (k & 2 ? hh : 0);
					}
					if(e.d.size() < 30000) e.d.push_back(d);
					c += ww;
				}
				b += hh;
			}
		}
		else if(cmd >= 0x80 && cmd < 0xA0) largo = 4;
		else if(cmd >= 0xA0 && cmd < 0xE0) return;
		i += largo;
	}
}

extern "C" void rexPantalla(const uint16_t* vram, int de_x, int de_y, int x, int y, int w, int h, int ancho, int alto)
{
	const bool cambio = de_x != ve.de_x || de_y != ve.de_y;
	// Hay juegos que dibujan sobre la misma imagen que enseñan, a veces sin limpiarla: cada cuadro empieza de nuevo.
	for(Escena& e : escenas)
	{
		const bool encima = !cambio && e.x1 >= 0 && e.uso == reloj && junta(e, de_x, de_y, de_x + w - 1, de_y + h - 1);
		e.seguidas = encima ? e.seguidas + 1 : 0;
		if(e.seguidas > 2 && reloj - e.limpia > 4) e.vieja = true;
	}
	reloj++;
	ve = {vram, de_x, de_y, x, y, w, h, ancho, alto};
	// Al enseñar una imagen, lo que se dibuje en las otras ya es de un cuadro nuevo.
	if(cambio) for(Escena& e : escenas) if(!junta(e, de_x, de_y, de_x + w - 1, de_y + h - 1)) e.vieja = true;
}

extern "C" void rexNiveles(int rayos, int reflejos, int detalle)
{
	niveles[0] = rayos; niveles[1] = reflejos; niveles[2] = detalle;
	rexOn = rayos || reflejos || detalle;
	if(!rexOn) for(Escena& e : escenas) e = Escena();
}

// La llama REX con su OpenGL puesto y la imagen del juego ya en `color` (de abajo hacia arriba). `cual`: su contexto.
extern "C"
#ifdef _WIN32
__declspec(dllexport)
#else
__attribute__((visibility("default")))
#endif
int retro_rex_luz(void* (*trae)(const char*), void* cual, unsigned color, int w, int h)
{
	if(!rexOn || !ve.vram || !ve.ancho || !ve.alto) return 0;
	if(!luz || contexto != cual)
	{
		// Con otro contexto, lo de antes ya no existe: no hay nada que soltar.
		if(!rexTraerGL(trae)) return -1;
		luz.reset(new Luz()); contexto = cual;
	}
	return luz->Pon(color, w, h);
}
