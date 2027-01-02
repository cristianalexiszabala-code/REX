// REX: el árbol de cajas (LBVH, en el orden de una curva de Morton) con los triángulos de un cuadro, para trazar rayos de
// verdad en todos nuestros motores. El sombreador lo camina sin pila: cada nodo dice a dónde seguir si el rayo no lo toca.
// armar.sh copia este archivo dentro del código de cada motor; cada uno pone sus triángulos (en PSP, RexScene.h).
// Guardar los triángulos de una consola para trazar rayos es idea de RT64 (N64); el código es nuestro. Firmado: CAZU
#pragma once

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <unordered_map>
#include <utility>
#include <vector>

// windows.h les da otro significado a estas palabras.
#undef small
#undef min
#undef max
#undef near
#undef far

struct RexVec { float x, y, z; };
static inline RexVec operator-(const RexVec &a, const RexVec &b) { return { a.x - b.x, a.y - b.y, a.z - b.z }; }
static inline RexVec operator+(const RexVec &a, const RexVec &b) { return { a.x + b.x, a.y + b.y, a.z + b.z }; }
static inline RexVec operator*(const RexVec &a, float k) { return { a.x * k, a.y * k, a.z * k }; }
static inline float RexDot(const RexVec &a, const RexVec &b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static inline RexVec RexCross(const RexVec &a, const RexVec &b) { return { a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x }; }

struct RexTri { RexVec v, a, b; float color; int small; float uv[6]; };  // A corner, two edges, RGB as a whole number (negative: it has holes), its texture.
struct RexNode { RexVec lo; float miss; RexVec hi; float leaf; };  // leaf: first triangle * 8 + how many, or -1.

class RexTree {
public:
	enum { MAX_TRIANGLES = 40000, WIDTH = 1024, SMALL = 32, MAX_SMALL = 256, TRIANGLE = 5 };

	// A texture at 32x32, for what a ray hits: its color, and where it's a hole (below zero).
	struct Small { float texels[SMALL * SMALL]; uint32_t color = 0; int holes = 0; };

	void Reset() {
		tris_.clear();
		draws_.clear();
		smalls_.clear();
		if (seen_.size() > 3000) {
			seen_.clear();
		}
		for (auto &s : suns_) {
			s.votes = 0;
		}
		sunCount_ = 0;
	}
	// Leaves the texels of the tree and its triangles in `texels`. False when there's nothing to trace.
	bool Build(int group);
	// How much of what's near the camera sees the sun: indoors, its shadows would be everywhere.
	float SeesSun(const RexVec &sun) const;
	bool Hit(const RexVec &o, const RexVec &d, float reach) const;

	std::vector<float> texels;
	int nodes = 0;
	int rows = 0;
	float scale = 1.0f;  // Half of the vertices are nearer than this.
	RexVec sun{};
	bool hasSun = false;

protected:
	struct Draw { int group, first, count; RexVec lo, hi; float near2; };
	struct Sun { RexVec dir; int votes; };
	int BuildNode(int lo, int hi, int bit);
	// Which of this frame's textures it is, or -1 if there's no room for more.
	int UseSmall(const Small &t) {
		for (size_t i = 0; i < smalls_.size(); i++) {
			if (smalls_[i] == t.texels) {
				return (int)i;
			}
		}
		if (smalls_.size() >= MAX_SMALL) {
			return -1;
		}
		smalls_.push_back(t.texels);
		return (int)smalls_.size() - 1;
	}

	std::unordered_map<uint64_t, Small> seen_;
	std::vector<RexTri> tris_, sorted_;
	std::vector<Draw> draws_;
	std::vector<const float *> smalls_;
	std::vector<RexNode> tree_;
	std::vector<std::pair<uint32_t, uint32_t>> order_, other_;
	std::vector<RexVec> points_;
	std::vector<float> dists_;
	Sun suns_[8]{};
	int sunCount_ = 0;
};

static inline uint32_t RexSpread(uint32_t x) {
	x = (x | (x << 16)) & 0x030000FF;
	x = (x | (x << 8)) & 0x0300F00F;
	x = (x | (x << 4)) & 0x030C30C3;
	return (x | (x << 2)) & 0x09249249;
}

inline int RexTree::BuildNode(int lo, int hi, int bit) {
	const int at = (int)tree_.size();
	tree_.push_back({ { 1e30f, 1e30f, 1e30f }, 0.0f, { -1e30f, -1e30f, -1e30f }, -1.0f });
	RexVec a = { 1e30f, 1e30f, 1e30f }, b = { -1e30f, -1e30f, -1e30f };
	const auto grow = [&](const RexVec &p, const RexVec &q) {
		a = { std::min(a.x, p.x), std::min(a.y, p.y), std::min(a.z, p.z) };
		b = { std::max(b.x, q.x), std::max(b.y, q.y), std::max(b.z, q.z) };
	};
	if (hi - lo <= 3) {
		for (int i = lo; i < hi; i++) {
			const RexTri &t = sorted_[i];
			grow(t.v, t.v);
			grow(t.v + t.a, t.v + t.a);
			grow(t.v + t.b, t.v + t.b);
		}
		tree_[at].leaf = (float)(lo * 8 + hi - lo);
	} else {
		int mid = lo;
		while (bit >= 0 && mid == lo) {
			const uint32_t mask = 1u << bit;
			if ((order_[lo].first & mask) != (order_[hi - 1].first & mask)) {
				mid = (int)(std::partition_point(order_.begin() + lo, order_.begin() + hi, [mask](const std::pair<uint32_t, uint32_t> &e) { return !(e.first & mask); }) - order_.begin());
			}
			bit--;
		}
		if (mid == lo) {
			mid = (lo + hi) / 2;
		}
		const int l = BuildNode(lo, mid, bit), r = BuildNode(mid, hi, bit);
		grow(tree_[l].lo, tree_[l].hi);
		grow(tree_[r].lo, tree_[r].hi);
	}
	tree_[at].lo = a;
	tree_[at].hi = b;
	tree_[at].miss = (float)tree_.size();
	return at;
}

inline bool RexTree::Build(int group) {
	nodes = 0;
	hasSun = false;
	dists_.clear();
	for (const Draw &d : draws_) {
		for (int i = d.first; d.group == group && i < d.first + d.count; i += 4) {
			if (tris_[i].v.z > 0.0f) {
				dists_.push_back(RexDot(tris_[i].v, tris_[i].v));
			}
		}
	}
	if (dists_.size() < 4) {
		return false;
	}
	std::nth_element(dists_.begin(), dists_.begin() + dists_.size() / 2, dists_.end());
	const float mid2 = dists_[dists_.size() / 2];
	scale = sqrtf(mid2);
	other_.clear();
	RexVec lo = { 1e30f, 1e30f, 1e30f }, hi = { -1e30f, -1e30f, -1e30f };
	for (const Draw &d : draws_) {
		// The sky is a box or a dome around the camera, far from it on every side.
		const bool around = d.lo.x < 0.0f && d.hi.x > 0.0f && d.lo.y < 0.0f && d.hi.y > 0.0f && d.lo.z < 0.0f && d.hi.z > 0.0f;
		if (d.group != group || (around && d.near2 > mid2 * 9.0f)) {
			continue;
		}
		for (int i = d.first; i < d.first + d.count; i++) {
			const RexVec c = tris_[i].v + (tris_[i].a + tris_[i].b) * 0.3333f;
			lo = { std::min(lo.x, c.x), std::min(lo.y, c.y), std::min(lo.z, c.z) };
			hi = { std::max(hi.x, c.x), std::max(hi.y, c.y), std::max(hi.z, c.z) };
			other_.push_back({ 0, (uint32_t)i });
		}
	}
	const int n = (int)other_.size();
	if (n < 4) {
		return false;
	}
	const RexVec size = hi - lo;
	const float k = 1023.0f / std::max(std::max(size.x, size.y), std::max(size.z, 1e-6f));
	for (auto &e : other_) {
		const RexTri &t = tris_[e.second];
		const RexVec c = (t.v + (t.a + t.b) * 0.3333f - lo) * k;
		e.first = RexSpread((uint32_t)std::max(c.x, 0.0f)) | (RexSpread((uint32_t)std::max(c.y, 0.0f)) << 1) | (RexSpread((uint32_t)std::max(c.z, 0.0f)) << 2);
	}
	order_.resize(n);
	for (int shift = 0; shift < 30; shift += 10) {
		uint32_t at[1025]{};
		for (const auto &e : other_) {
			at[((e.first >> shift) & 1023) + 1]++;
		}
		for (int i = 0; i < 1024; i++) {
			at[i + 1] += at[i];
		}
		for (const auto &e : other_) {
			order_[at[(e.first >> shift) & 1023]++] = e;
		}
		order_.swap(other_);
	}
	order_.swap(other_);
	sorted_.resize(n);
	for (int i = 0; i < n; i++) {
		sorted_[i] = tris_[order_[i].second];
	}
	tree_.clear();
	BuildNode(0, n, 29);

	nodes = (int)tree_.size();
	const int pictures = nodes * 2 + n * TRIANGLE;
	rows = (pictures + (int)smalls_.size() * SMALL * SMALL / 4 + WIDTH - 1) / WIDTH;
	texels.resize((size_t)rows * WIDTH * 4);
	memcpy(texels.data(), tree_.data(), nodes * sizeof(RexNode));
	float *t = texels.data() + nodes * 8;
	for (const RexTri &s : sorted_) {
		const float at = s.small < 0 ? -1.0f : (float)(pictures + s.small * SMALL * SMALL / 4);
		const float out[TRIANGLE * 4] = { s.v.x, s.v.y, s.v.z, s.color, s.a.x, s.a.y, s.a.z, at, s.b.x, s.b.y, s.b.z, 0.0f, s.uv[0], s.uv[1], s.uv[2], s.uv[3], s.uv[4], s.uv[5], 0.0f, 0.0f };
		memcpy(t, out, sizeof(out));
		t += TRIANGLE * 4;
	}
	for (const float *s : smalls_) {
		memcpy(t, s, sizeof(Small::texels));
		t += SMALL * SMALL;
	}
	int votes = 0;
	for (int i = 0; i < sunCount_; i++) {
		if (suns_[i].votes > votes) {
			votes = suns_[i].votes;
			sun = suns_[i].dir;
			hasSun = true;
		}
	}
	return true;
}

inline bool RexTree::Hit(const RexVec &o, const RexVec &d, float reach) const {
	const auto inv = [](float x) { return 1.0f / (fabsf(x) < 1e-7f ? 1e-7f : x); };
	const RexVec q = { inv(d.x), inv(d.y), inv(d.z) };
	for (int i = 0; i < nodes;) {
		const RexNode &e = tree_[i];
		const float x0 = (e.lo.x - o.x) * q.x, x1 = (e.hi.x - o.x) * q.x, y0 = (e.lo.y - o.y) * q.y, y1 = (e.hi.y - o.y) * q.y, z0 = (e.lo.z - o.z) * q.z, z1 = (e.hi.z - o.z) * q.z;
		const float in = std::max(std::max(std::min(x0, x1), std::min(y0, y1)), std::max(std::min(z0, z1), 0.0f));
		const float out = std::min(std::min(std::max(x0, x1), std::max(y0, y1)), std::min(std::max(z0, z1), reach));
		if (in > out) {
			i = (int)e.miss;
			continue;
		}
		if (e.leaf >= 0.0f) {
			const int first = (int)e.leaf / 8, count = (int)e.leaf % 8;
			for (int j = first; j < first + count; j++) {
				const RexTri &t = sorted_[j];
				const RexVec p = RexCross(d, t.b);
				const float det = RexDot(t.a, p);
				if (det == 0.0f) {
					continue;
				}
				const RexVec s = o - t.v, c = RexCross(s, t.a);
				const float u = RexDot(s, p) / det, v = RexDot(d, c) / det, l = RexDot(t.b, c) / det;
				if (u >= 0.0f && v >= 0.0f && u + v <= 1.0f && l > 0.0f && l < reach) {
					return true;
				}
			}
		}
		i++;
	}
	return false;
}

inline float RexTree::SeesSun(const RexVec &to) const {
	int seen = 0, total = 0;
	const int n = (int)sorted_.size();
	for (int i = 0; i < 64; i++) {
		const RexTri &t = sorted_[(size_t)i * n / 64];
		const RexVec c = t.v + (t.a + t.b) * 0.3333f;
		if (c.z <= 0.0f || RexDot(c, c) > scale * scale * 4.0f) {
			continue;
		}
		total++;
		// From a little above, whichever way it faces.
		seen += !Hit(c + to * (scale * 0.02f), to, scale * 4.0f);
	}
	return total < 8 ? 1.0f : (float)seen / total;
}
