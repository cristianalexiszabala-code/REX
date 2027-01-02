// REX: la luz con rayos para motores de OpenGL que solo dan la imagen ya proyectada (PS2REX). La consola nos da de cada
// punto dónde cae en la pantalla y su profundidad; con 1/Q, que usa para las texturas, se averigua a qué distancia está cada
// profundidad y se rearman los objetos. También se averiguan el piso y cuánto se movió la cámara desde el cuadro anterior.
// Los sombreadores son los de RexSombras.h y el árbol, el de RexArbol.h. Firmado: CAZU
#pragma once

#include <cstdio>
#include <string>
#include "RexArbol.h"
#include "RexSombras.h"

struct RexPunto { float x, y; uint32_t z; uint32_t color; float s, t, q; };

class RexLuzGL : public RexTree
{
public:
	int rays = 0, mirror = 0, detail = 0;  // Los niveles de rex_luz, rex_reflejos y rex_detalle.
	bool On() const { return rays > 0 || mirror > 0 || detail > 0; }

	struct World { GLuint color = 0, depth = 0; float x = 0, y = 0, w = 0, h = 0, scale = 1; };
	World world;
	uint32_t worldPtr = ~0u;
	bool lit = false;
	int flips = 0;
	uint32_t nearest = 0;  // La profundidad más cercana del mundo (en PS2, más alta es más cerca).
	size_t Count() const { return raw_.size() / 3; }

	void NewFrame()
	{
		Reset();
		raw_.clear();
		rawSmall_.clear();
		samples_.clear();
		worldPtr = ~0u;
		lit = false;
		flips = 0;
		nearest = 0;
	}

	// small: la textura en chico o -1; flags: 1 = tiene huecos, 2 = su Q dice la distancia, 4 = lleva textura.
	// id: cuál objeto es, si la consola lo dice; si no, se reconoce por sus coordenadas de textura.
	void Add(const RexPunto* p, size_t count, int small, int flags, uint64_t id = 0)
	{
		for(size_t i = 0; i + 2 < count && Count() < MAX_TRIANGLES; i += 3)
		{
			if((p[i].x - p[i + 1].x) * (p[i].y - p[i + 2].y) == (p[i].x - p[i + 2].x) * (p[i].y - p[i + 1].y)) continue;
			raw_.insert(raw_.end(), p + i, p + i + 3);
			rawSmall_.push_back({small, flags, id});
			for(int k = 0; k < 3; k++) nearest = std::max(nearest, p[i + k].z);
			if((flags & 2) && samples_.size() < 3000) samples_.push_back({p[i].q * unit_, p[i].z});
		}
	}
	int Use(const Small& t) { return UseSmall(t); }
	std::unordered_map<uint64_t, Small>& Smalls() { return seen_; }

	// Para consolas de las que sí se sabe: z = slope * 1/distancia + base, y el ángulo de la cámara.
	void Known(double slope, double base, float tanX, float tanY) { known_ = true; slope_ = slope; base_ = base; TAN_X = tanX; TAN_Y = tanY; }

	// Le pone la luz al mundo, sobre su misma imagen. Deja OpenGL movido: quien llama repone lo suyo.
	void Light()
	{
		lit = true;
		if(!On() || world.w < 64 || world.h < 64 || Count() < 20 || !Fit() || !Prepare()) return;
		const int w = (int)(world.w * world.scale), h = (int)(world.h * world.scale);
		const int half = world.scale > 1 ? 2 : 1, rw = w / half, rh = h / half;
		const bool trace = rays >= 4 && Scene();
		const int level = std::min(rays, 3);
		Target(copy_, w, h, GL_RGBA8, true);
		Target(atlas_, rw * 4, rh, GL_RGBA8, false);
		Target(out_, w, h, GL_RGBA8, false);

		glDisable(GL_SCISSOR_TEST); glDisable(GL_BLEND); glDisable(GL_DEPTH_TEST);
		glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE);
		const int x = (int)(world.x * world.scale), y = (int)(world.y * world.scale);
		if(!source_) glGenFramebuffers(1, &source_);
		glBindFramebuffer(GL_FRAMEBUFFER, source_);
		glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, world.color, 0);
		glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D, world.depth, 0);
		glBindFramebuffer(GL_READ_FRAMEBUFFER, source_); glBindFramebuffer(GL_DRAW_FRAMEBUFFER, copy_.fbo);
		glBlitFramebuffer(x, y, x + w, y + h, 0, 0, w, h, GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT, GL_NEAREST);

		static const float shadow[4] = {0.0f, 0.6f, 0.95f, 1.0f}, light[4] = {0.0f, 0.5f, 0.9f, 1.2f}, count[4] = {0, 4, 4, 8}, steps[4] = {0, 6, 8, 12};
		if(!trace) Floor(0);
		RexUB ub{
		    {(float)(slope_ / 4294967296.0), (float)(-base_ / 4294967296.0), TAN_X, TAN_Y},
		    {(float)rw, (float)rh, (float)w, (float)h},
		    {shadow[level], light[level], count[level], steps[level]},
		    {up_.x, up_.y, up_.z, mirror > 0 ? (mirror > 1 ? 0.8f : 0.4f) : 0.0f},
		    {0.0f, 0.0f, detail > 0 ? (detail > 1 ? 1.3f : 0.7f) : 0.0f, std::max(1.0f, world.scale)},
		};
		ub.before[3] = (float)(1 / 4294967296.0 + nearest / 4294967296.0 * 6e-8);  // Enteros guardados en un decimal de 32 bits.
		GLuint rayImage = atlas_.color;
		glBindVertexArray(vao_);
		if(trace)
		{
			Frame(ub);
			Pass(path_, atlas_, 0, rw * 4, rh, copy_.color, copy_.depth, triangles_, ub, false);
			Target(history_[0], rw * 4, rh, GL_RGBA8, false); Target(history_[1], rw * 4, rh, GL_RGBA8, false);
			side_ ^= 1;
			Pass(mix_, history_[side_], 0, rw * 4, rh, atlas_.color, history_[side_ ^ 1].color, 0, ub, false);
			rayImage = history_[side_].color;
		}
		else
		{
			hasBefore_ = false;
			ub.far_[1] = 0.25f;
			if(level > 0) Pass(rays_, atlas_, 0, rw, rh, copy_.color, copy_.depth, 0, ub, false);
			if(mirror > 0) Pass(mirror_, atlas_, rw, rw, rh, copy_.color, copy_.depth, 0, ub, false);
		}
		Pass(lit_, out_, 0, w, h, copy_.color, copy_.depth, rayImage, ub, true);
		glBindFramebuffer(GL_READ_FRAMEBUFFER, out_.fbo); glBindFramebuffer(GL_DRAW_FRAMEBUFFER, source_);
		// El alfa es del juego: muchos lo usan después para sus efectos.
		glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_FALSE);
		glUseProgram(back_); glActiveTexture(GL_TEXTURE0); glBindTexture(GL_TEXTURE_2D, out_.color); Filter(GL_NEAREST);
		glUniform1i(glGetUniformLocation(back_, "tex"), 0);
		glViewport(x, y, w, h); glDrawArrays(GL_TRIANGLES, 0, 3);
		glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE);
		glBindFramebuffer(GL_FRAMEBUFFER, 0);
		glBindVertexArray(0);
	}

	void Release()
	{
		for(Image* i : {&copy_, &atlas_, &out_, &history_[0], &history_[1]}) Free(*i);
		for(GLuint* p : {&rays_, &mirror_, &lit_, &path_, &mix_, &back_}) { if(*p) glDeleteProgram(*p); *p = 0; }
		if(triangles_) glDeleteTextures(1, &triangles_);
		if(source_) glDeleteFramebuffers(1, &source_);
		if(vao_) glDeleteVertexArrays(1, &vao_);
		triangles_ = source_ = vao_ = 0;
		hasBefore_ = false; failed_ = false; rowsMade_ = 0;
	}

protected:
	// La PS2 no dice el ángulo de la cámara: el de casi todos los juegos de la época, a 4:3.
	float TAN_Y = 0.55f, TAN_X = TAN_Y * 4.0f / 3.0f;
	bool known_ = false;
	struct Image { GLuint fbo = 0, color = 0, depth = 0; int w = 0, h = 0; };
	struct Kind { int small, flags; uint64_t id; };
	struct Seen { RexVec p[3]; bool twice; };

	static void Filter(GLint f)
	{
		glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, f); glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, f);
		glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE); glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
	}
	static void Free(Image& i)
	{
		if(i.fbo) glDeleteFramebuffers(1, &i.fbo);
		if(i.color) glDeleteTextures(1, &i.color);
		if(i.depth) glDeleteTextures(1, &i.depth);
		i = Image();
	}
	void Target(Image& i, int w, int h, GLint format, bool depth)
	{
		if(i.w == w && i.h == h) return;
		if(&i == &history_[0] || &i == &history_[1]) hasBefore_ = false;
		Free(i);
		i.w = w; i.h = h;
		glActiveTexture(GL_TEXTURE0);
		glGenFramebuffers(1, &i.fbo); glBindFramebuffer(GL_FRAMEBUFFER, i.fbo);
		glGenTextures(1, &i.color); glBindTexture(GL_TEXTURE_2D, i.color);
		glTexImage2D(GL_TEXTURE_2D, 0, format, w, h, 0, GL_RGBA, GL_UNSIGNED_BYTE, nullptr); Filter(GL_NEAREST);
		glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, i.color, 0);
		if(depth)
		{
			glGenTextures(1, &i.depth); glBindTexture(GL_TEXTURE_2D, i.depth);
			glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT32F, w, h, 0, GL_DEPTH_COMPONENT, GL_FLOAT, nullptr); Filter(GL_NEAREST);
			glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D, i.depth, 0);
		}
	}

	static GLuint Program(const std::string& body, const char* vertex = nullptr, const char* fragment = nullptr)
	{
#ifdef GLES_COMPATIBILITY
		const std::string head = "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n";
#else
		const std::string head = "#version 330\n";
#endif
		const std::string vs = head + "out vec2 v_texcoord;\nvoid main() {\n  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));\n  v_texcoord = p;\n  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);\n}\n", fs = head + (fragment ? fragment : body.c_str()), vs2 = vertex ? head + vertex : vs;
		const GLuint program = glCreateProgram();
		for(int i = 0; i < 2; i++)
		{
			const GLuint s = glCreateShader(i ? GL_FRAGMENT_SHADER : GL_VERTEX_SHADER);
			const char* text = i ? fs.c_str() : vs2.c_str();
			glShaderSource(s, 1, &text, nullptr); glCompileShader(s); glAttachShader(program, s); glDeleteShader(s);
		}
		glLinkProgram(program);
		GLint ok = 0; glGetProgramiv(program, GL_LINK_STATUS, &ok);
		if(ok) return program;
		char log[600] = ""; glGetProgramInfoLog(program, sizeof(log), nullptr, log);
		fprintf(stderr, "REX luz: %s\n", log);
		glDeleteProgram(program);
		return 0;
	}
	static std::string Body(const char* functions, std::initializer_list<const char*> parts)
	{
		std::string s = "uniform sampler2D tex;\nuniform sampler2D prof;\nuniform sampler2D rays;\n";
		for(const char* n : Names()) s += std::string("uniform vec4 ") + n + ";\n";
		s += "in vec2 v_texcoord;\nout vec4 fragColor0;\n#define TEX texture\n"
		     "#define DIST(q) (1.0 / max((TEX(prof, q).r + u_proj.y) / u_proj.x, 0.00001))\n#define FOG(z) 1.0\n";
		s += functions;
		s += "void main() {\n";
		for(const char* p : parts) s += p;
		return s + "  fragColor0 = outColor;\n}\n";
	}
	static const std::array<const char*, 12>& Names()
	{
		static const std::array<const char*, 12> names = {"u_proj", "u_size", "u_how", "u_up", "u_fog", "u_geo", "u_sun", "u_far", "u_back0", "u_back1", "u_back2", "u_before"};
		return names;
	}
	bool Prepare()
	{
		if(failed_) return false;
		if(!vao_) glGenVertexArrays(1, &vao_);
		if(lit_) return true;
		static const char* const column = "  float column = floor(v_texcoord.x * 4.0);\n  vec2 rexAt = vec2(v_texcoord.x * 4.0 - column, v_texcoord.y);\n#define v_texcoord rexAt\n";
		rays_ = Program(Body("", {rexPointFs, rexRaysFs}));
		mirror_ = Program(Body("", {rexPointFs, rexMirrorFs}));
		lit_ = Program(Body("", {rexLitFs}));
		path_ = Program(Body(rexTraceFunctions, {column, rexPointFs, rexPathFs}));
		mix_ = Program(Body("", {rexMixFs}));
		back_ = Program("uniform sampler2D tex;\nin vec2 v_texcoord;\nout vec4 fragColor0;\nvoid main() { fragColor0 = texture(tex, v_texcoord); }\n");
		failed_ = !rays_ || !mirror_ || !lit_ || !path_ || !mix_ || !back_;
		return !failed_;
	}
	void Pass(GLuint program, const Image& to, int x, int w, int h, GLuint a, GLuint b, GLuint c, const RexUB& ub, bool smooth)
	{
		glBindFramebuffer(GL_FRAMEBUFFER, to.fbo);
		glViewport(x, 0, w, h);
		glUseProgram(program);
		static const char* const images[3] = {"tex", "prof", "rays"};
		const GLuint bound[3] = {a, b, c};
		for(int i = 0; i < 3; i++)
		{
			glActiveTexture(GL_TEXTURE0 + i); glBindTexture(GL_TEXTURE_2D, bound[i]);
			if(bound[i]) Filter(i == 0 && smooth ? GL_LINEAR : GL_NEAREST);
			glUniform1i(glGetUniformLocation(program, images[i]), i);
		}
		const float* v = reinterpret_cast<const float*>(&ub);
		for(size_t i = 0; i < Names().size(); i++) glUniform4fv(glGetUniformLocation(program, Names()[i]), 1, v + i * 4);
		glDrawArrays(GL_TRIANGLES, 0, 3);
	}

	// z = slope * Q + base: la recta en la que caen casi todos los puntos del mundo.
	bool Fit()
	{
		if(known_) return true;
		const size_t n = samples_.size();
		if(n < 20) return slope_ > 0;
		// Cada juego mide a su manera: se lleva a una escala en la que los sombreadores distinguen el cielo de lo lejano.
		sizes_.clear();
		for(auto& s : samples_) if(s.first > 0 && s.first < 1e30f) sizes_.push_back(s.first);
		if(sizes_.size() < 20) return false;
		std::nth_element(sizes_.begin(), sizes_.begin() + sizes_.size() / 2, sizes_.end());
		const float middle = sizes_[sizes_.size() / 2];
		if(middle < 1 / 3000.0f || middle > 1)
		{
			const float k = 1 / (200 * middle);
			if(!(unit_ * k > 1e-30f && unit_ * k < 1e30f)) return false;
			unit_ *= k;
			for(auto& s : samples_) s.first *= k;
			slope_ = 0; hasBefore_ = false; before_.clear();
		}
		double low = 1e300, high = -1e300;
		for(auto& s : samples_) { low = std::min(low, (double)s.second); high = std::max(high, (double)s.second); }
		const double off = (high - low) * 0.002 + 2;
		const auto in = [&](double a, double b) { int c = 0; for(auto& s : samples_) c += std::fabs(s.second - a * s.first - b) < off; return c; };
		double a = slope_, b = base_; int best = a > 0 ? in(a, b) : 0;
		uint32_t seed = 12345;
		const auto random = [&]() { seed = seed * 1664525 + 1013904223; return (seed >> 8) % n; };
		for(int i = 0; i < 48 && best < (int)(n * 9 / 10); i++)
		{
			const auto &p = samples_[random()], &q = samples_[random()];
			if(p.first == q.first) continue;
			const double s = ((double)p.second - q.second) / ((double)p.first - q.first), t = p.second - s * p.first;
			const int c = s > 0 ? in(s, t) : 0;
			if(c > best) { best = c; a = s; b = t; }
		}
		if(best < (int)(n * 4 / 10)) return false;
		double sq = 0, sz = 0, sqq = 0, sqz = 0, m = 0;
		for(auto& s : samples_)
			if(std::fabs(s.second - a * s.first - b) < off) { sq += s.first; sz += s.second; sqq += (double)s.first * s.first; sqz += (double)s.first * s.second; m++; }
		const double d = m * sqq - sq * sq;
		if(d > 0) { const double s = (m * sqz - sq * sz) / d; if(s > 0) { a = s; b = (sz - s * sq) / m; } }
		slope_ = a; base_ = b;
		return true;
	}

	// Los triángulos del cuadro, rearmados delante de la cámara (x a la derecha, y hacia abajo, z hacia adentro).
	bool Scene()
	{
		tris_.clear(); draws_.clear();
		const float cx = world.x + world.w * 0.5f, cy = world.y + world.h * 0.5f;
		std::unordered_map<uint64_t, Seen> now;
		Draw all{0, 0, 0, {}, {}, 0};
		const size_t count = Count();
		std::vector<float> depth;
		for(size_t i = 0; i < count; i += 1 + count / 2000) { const double q = (raw_[i * 3].z - base_) / slope_; if(q > 0) depth.push_back((float)(1 / q)); }
		if(depth.size() < 4) return false;
		std::nth_element(depth.begin(), depth.begin() + depth.size() / 2, depth.end());
		const float limit = depth[depth.size() / 2] * 12;  // Cielos: a esa distancia nada da sombra.
		for(size_t i = 0; i < count; i++)
		{
			const RexPunto* r = &raw_[i * 3];
			RexVec p[3]; bool ok = true;
			for(int k = 0; k < 3; k++)
			{
				const double q = (r[k].z - base_) / slope_;
				const float z = q > 1e-30 ? (float)(1 / q) : 1e30f;
				ok = ok && z < limit;
				p[k] = {(r[k].x - cx) / (world.w * 0.5f) * TAN_X * z, (r[k].y - cy) / (world.h * 0.5f) * TAN_Y * z, z};
			}
			if(!ok) continue;
			const Kind kind = rawSmall_[i];
			RexTri t{p[0], p[1] - p[0], p[2] - p[0], 0, kind.small};
			uint32_t rgb = 0;
			for(int s = 0; s < 24; s += 8) { const uint32_t c = (r[2].color >> s) & 255; rgb |= std::min(255u, kind.flags & 4 ? c * 2 : c) << s; }
			t.color = kind.flags & 1 ? -(float)rgb - 1.0f : (float)rgb;
			float uv[3][2];
			uint64_t key = kind.id;
			for(int k = 0; k < 3; k++)
			{
				const float q = (kind.flags & 2) && r[k].q != 0 ? r[k].q : 1.0f;
				uv[k][0] = r[k].s / q; uv[k][1] = r[k].t / q;
				key = (key ^ (uint64_t)(int64_t)std::lround(uv[k][0] * 2048) ^ ((uint64_t)(int64_t)std::lround(uv[k][1] * 2048) << 24)) * 0x9E3779B97F4A7C15ULL;
				key ^= key >> 31;
			}
			const float u = std::floor(uv[0][0]), v = std::floor(uv[0][1]);
			const float coords[6] = {uv[0][0] - u, uv[0][1] - v, uv[1][0] - uv[0][0], uv[1][1] - uv[0][1], uv[2][0] - uv[0][0], uv[2][1] - uv[0][1]};
			std::memcpy(t.uv, coords, sizeof(coords));
			tris_.push_back(t);
			if(kind.flags & 2)
			{
				auto it = now.find(key);
				if(it != now.end()) it->second.twice = true;
				else now[key] = Seen{{p[0], p[1], p[2]}, false};
			}
		}
		all.count = (int)tris_.size();
		all.lo = {1, 1, 1}; all.hi = {-1, -1, -1};
		draws_.push_back(all);
		moved_ = Camera(now);
		before_.swap(now);
		if(!Build(0)) return false;

		glActiveTexture(GL_TEXTURE0);
		if(!triangles_) glGenTextures(1, &triangles_);
		glBindTexture(GL_TEXTURE_2D, triangles_);
		if(rows > rowsMade_ || rows * 4 < rowsMade_)
		{
			rowsMade_ = rows + rows / 2;
			glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA32F, WIDTH, rowsMade_, 0, GL_RGBA, GL_FLOAT, nullptr);
		}
		glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
		glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, WIDTH, rows, GL_RGBA, GL_FLOAT, texels.data());
		return true;
	}

	// De este cuadro al anterior, con los triángulos que llevan la misma parte de la misma textura (método de Horn). Lo que
	// se mueve por su cuenta queda lejos del resultado y se va descartando.
	bool Camera(const std::unordered_map<uint64_t, Seen>& now)
	{
		struct Pair { RexVec a, b; };
		std::vector<Pair> pairs;
		for(auto& e : now)
		{
			const auto it = before_.find(e.first);
			if(it == before_.end() || it->second.twice || e.second.twice) continue;
			for(int k = 0; k < 3; k++) pairs.push_back({e.second.p[k], it->second.p[k]});
			if(pairs.size() > 3000) break;
		}
		if(pairs.size() < 9) return false;
		float limit = 1e30f;
		std::vector<float> error(pairs.size());
		float (&r)[3][3] = turn_;
		for(int pass = 0; pass < 6; pass++)
		{
			double ca[3]{}, cb[3]{}, s[3][3]{}, n = 0;
			const auto use = [&](auto f) { for(size_t i = 0; i < pairs.size(); i++) if(pass == 0 || error[i] <= limit) { const float w = 1 / (pairs[i].a.z * pairs[i].a.z); f(pairs[i], (double)w); } };
			use([&](const Pair& p, double w) { ca[0] += p.a.x * w; ca[1] += p.a.y * w; ca[2] += p.a.z * w; cb[0] += p.b.x * w; cb[1] += p.b.y * w; cb[2] += p.b.z * w; n += w; });
			if(n <= 0) return false;
			for(int i = 0; i < 3; i++) { ca[i] /= n; cb[i] /= n; }
			use([&](const Pair& p, double w) {
				const double a[3] = {p.a.x - ca[0], p.a.y - ca[1], p.a.z - ca[2]}, b[3] = {p.b.x - cb[0], p.b.y - cb[1], p.b.z - cb[2]};
				for(int i = 0; i < 3; i++) for(int j = 0; j < 3; j++) s[i][j] += a[i] * b[j] * w;
			});
			double m[4][4] = {
			    {s[0][0] + s[1][1] + s[2][2], s[1][2] - s[2][1], s[2][0] - s[0][2], s[0][1] - s[1][0]},
			    {0, s[0][0] - s[1][1] - s[2][2], s[0][1] + s[1][0], s[2][0] + s[0][2]},
			    {0, 0, -s[0][0] + s[1][1] - s[2][2], s[1][2] + s[2][1]},
			    {0, 0, 0, -s[0][0] - s[1][1] + s[2][2]}};
			double top = 1e-300;
			for(int i = 0; i < 4; i++) for(int j = 0; j < i; j++) m[i][j] = m[j][i];
			for(auto& l : m) { double sum = 0; for(double x : l) sum += std::fabs(x); top = std::max(top, sum); }
			for(int i = 0; i < 4; i++) m[i][i] += top;
			for(auto& l : m) for(double& x : l) x /= top;
			// El giro es el vector propio mayor: se eleva la matriz al cuadrado hasta que solo queda él.
			for(int k = 0; k < 30; k++)
			{
				double t[4][4], big = 0;
				for(int i = 0; i < 4; i++) for(int j = 0; j < 4; j++) { t[i][j] = 0; for(int l = 0; l < 4; l++) t[i][j] += m[i][l] * m[l][j]; big = std::max(big, std::fabs(t[i][j])); }
				if(big <= 0) return false;
				for(int i = 0; i < 4; i++) for(int j = 0; j < 4; j++) m[i][j] = t[i][j] / big;
			}
			int c = 0;
			for(int i = 1; i < 4; i++) if(m[i][i] > m[c][c]) c = i;
			double q[4], len = 0;
			for(int i = 0; i < 4; i++) { q[i] = m[i][c]; len += q[i] * q[i]; }
			len = std::sqrt(len);
			for(double& x : q) x /= len;
			const double w = q[0], x = q[1], y = q[2], z = q[3];
			const double R[3][3] = {{1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)}, {2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)}, {2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)}};
			for(int i = 0; i < 3; i++)
			{
				for(int j = 0; j < 3; j++) r[i][j] = (float)R[i][j];
				shift_[i] = (float)(cb[i] - R[i][0] * ca[0] - R[i][1] * ca[1] - R[i][2] * ca[2]);
			}
			for(size_t i = 0; i < pairs.size(); i++) { const RexVec d = Move(pairs[i].a) - pairs[i].b; error[i] = RexDot(d, d) / (pairs[i].b.z * pairs[i].b.z); }
			std::vector<float> sorted = error;
			std::nth_element(sorted.begin(), sorted.begin() + sorted.size() / 2, sorted.end());
			limit = sorted[sorted.size() / 2] * 4 + 1e-10f;
		}
		return limit < 0.0004f * 4;  // La mitad de los puntos, a menos del 2 %.
	}
	RexVec Move(const RexVec& a) const
	{
		return {turn_[0][0] * a.x + turn_[0][1] * a.y + turn_[0][2] * a.z + shift_[0], turn_[1][0] * a.x + turn_[1][1] * a.y + turn_[1][2] * a.z + shift_[1], turn_[2][0] * a.x + turn_[2][1] * a.y + turn_[2][2] * a.z + shift_[2]};
	}

	// Hacia dónde es arriba: de lo que mira más o menos hacia arriba, lo que más superficie tiene.
	void Floor(float keep)
	{
		if(tris_.empty()) { if(keep == 0) up_ = {0, -1, 0}; return; }
		RexVec sum = up_ * 1e-9f;
		for(int pass = 0; pass < 2; pass++)
		{
			const RexVec from = pass == 0 ? up_ : sum;
			const float len = std::sqrt(RexDot(from, from));
			sum = {0, 0, 0};
			for(const RexTri& t : tris_)
			{
				RexVec n = RexCross(t.a, t.b);
				const float l = std::sqrt(RexDot(n, n)), d = RexDot(n, from) / (l * len);
				if(!(std::fabs(d) > (pass == 0 ? 0.75f : 0.95f))) continue;
				const float area = l / (1 + t.v.z * t.v.z / (scale * scale));
				sum = sum + n * ((d < 0 ? -area : area) / l);
			}
			if(!(RexDot(sum, sum) > 0)) return;
		}
		sum = sum * (1 / std::sqrt(RexDot(sum, sum)));
		up_ = up_ * keep + sum * (1 - keep);
		up_ = up_ * (1 / std::sqrt(RexDot(up_, up_)));
	}

	void Frame(RexUB& ub)
	{
		const bool follows = hasBefore_ && moved_;
		if(follows)
		{
			// El sol y el arriba giran con el mundo: van con la inversa del giro.
			const auto back = [&](const RexVec& a) { return RexVec{turn_[0][0] * a.x + turn_[1][0] * a.y + turn_[2][0] * a.z, turn_[0][1] * a.x + turn_[1][1] * a.y + turn_[2][1] * a.z, turn_[0][2] * a.x + turn_[1][2] * a.y + turn_[2][2] * a.z}; };
			up_ = back(up_); sun_ = back(sun_);
		}
		Floor(hasBefore_ ? 0.9f : 0.0f);
		// Siempre a la misma altura, para que los errores de cada cuadro no se sumen.
		RexVec flat = sun_ - up_ * RexDot(sun_, up_);
		float len = std::sqrt(RexDot(flat, flat));
		if(len < 0.01f) { flat = RexCross(up_, {0, 0, 1}); len = std::sqrt(RexDot(flat, flat)) + 1e-6f; }
		sun_ = up_ * 0.847f + flat * (0.531f / len);
		const float sees = std::min(1.0f, std::max(0.0f, (SeesSun(sun_) - 0.15f) * 3.0f));
		seen_sun_ = hasBefore_ ? seen_sun_ + (sees - seen_sun_) * 0.08f : sees;

		ub.up[0] = up_.x; ub.up[1] = up_.y; ub.up[2] = up_.z;
		ub.geo[0] = (float)nodes; ub.geo[1] = (float)(nodes * 2);
		ub.geo[2] = (float)(count_++ % 1024) * 0.618034f; ub.geo[2] -= std::floor(ub.geo[2]);
		ub.geo[3] = rays > 4 ? 2.0f : 1.0f;
		ub.sun[0] = sun_.x; ub.sun[1] = sun_.y; ub.sun[2] = sun_.z; ub.sun[3] = 0.5f;
		ub.far_[0] = scale; ub.far_[1] = 0.25f; ub.far_[2] = follows ? 1.0f + ((count_ + 1) >> 1 & 1) : 0.0f; ub.far_[3] = seen_sun_ * 0.5f;
		ub.before[0] = TAN_X; ub.before[1] = TAN_Y; ub.before[2] = scaleBefore_;
		for(int i = 0; i < 3; i++) { for(int j = 0; j < 3; j++) ub.back[i][j] = turn_[i][j]; ub.back[i][3] = shift_[i]; }
		scaleBefore_ = scale; hasBefore_ = true;
	}

	std::vector<RexPunto> raw_;
	std::vector<Kind> rawSmall_;
	std::vector<std::pair<float, uint32_t>> samples_;
	std::unordered_map<uint64_t, Seen> before_;
	std::vector<float> sizes_;
	double slope_ = 0, base_ = 0;
	float unit_ = 1;
	float turn_[3][3]{}, shift_[3]{}, scaleBefore_ = 1, seen_sun_ = 1;
	RexVec up_{0, -1, 0}, sun_{0.4f, -0.85f, -0.35f};
	bool moved_ = false, hasBefore_ = false, failed_ = false;
	uint32_t count_ = 0;
	int side_ = 0, rowsMade_ = 0;
	Image copy_, atlas_, out_, history_[2];
	GLuint rays_ = 0, mirror_ = 0, lit_ = 0, path_ = 0, mix_ = 0, back_ = 0, triangles_ = 0, source_ = 0, vao_ = 0;
};
