// REX: el árbol de cajas (cortadas donde quedan más chicas, SAH) con los triángulos de un cuadro, para trazar rayos de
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

struct RexBox {
	RexVec lo = { 1e30f, 1e30f, 1e30f }, hi = { -1e30f, -1e30f, -1e30f };
	void Grow(const RexVec &a, const RexVec &b) {
		lo = { std::min(lo.x, a.x), std::min(lo.y, a.y), std::min(lo.z, a.z) };
		hi = { std::max(hi.x, b.x), std::max(hi.y, b.y), std::max(hi.z, b.z) };
	}
	float Side() const {
		const RexVec s = hi - lo;
		return s.x * s.y + s.y * s.z + s.z * s.x;
	}
};

class RexTree {
public:
	enum { MAX_TRIANGLES = 40000, WIDTH = 1024, SMALL = 32, MAX_SMALL = 256, TRIANGLE = 5, BINS = 12, LEAF = 3, LAMPS = 8 };

	// A texture at 32x32, for what a ray hits: its color, and where it's a hole (below zero).
	struct Small { float texels[SMALL * SMALL]; mutable uint32_t color = 0; int holes = 0; mutable int place = -1; mutable uint32_t frame = 0; };

	void Reset() {
		tris_.clear();
		draws_.clear();
		smalls_.clear();
		colors_.clear();
		frame_++;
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
	int lamps = 0;  // Things that shine on their own: lanterns, bulbs.
	float scale = 1.0f;  // Half of the vertices are nearer than this.
	RexVec sun{};
	bool hasSun = false;

protected:
	struct Draw { int group, first, count; RexVec lo, hi; float near2; };
	struct Sun { RexVec dir; int votes; };
	struct Lamp { RexVec mid, color, face; float area, radius, rank; };
	void FindLamps(float *out);
	int BuildNode(int lo, int hi);
	struct Box { RexVec lo, hi, mid; int which; };
	// Which of this frame's textures it is, or -1 if there's no room for more.
	int UseSmall(const Small &t) {
		if (t.frame == frame_) {
			return t.place;
		}
		t.frame = frame_;
		t.place = smalls_.size() < MAX_SMALL ? (int)smalls_.size() : -1;
		if (t.place >= 0) {
			smalls_.push_back(t.texels);
			if (!t.color) {
				uint32_t sum[3]{};
				for (float x : t.texels) {
					const uint32_t c = (uint32_t)(x < 0.0f ? -x - 1.0f : x);
					for (int k = 0; k < 3; k++) {
						sum[k] += (c >> (k * 8)) & 255;
					}
				}
				t.color = 0xFF000000 | sum[0] / (SMALL * SMALL) | (sum[1] / (SMALL * SMALL)) << 8 | (sum[2] / (SMALL * SMALL)) << 16;
			}
			colors_.push_back(t.color);
		}
		return t.place;
	}

	std::unordered_map<uint64_t, Small> seen_;
	std::vector<RexTri> tris_, sorted_;
	std::vector<Draw> draws_;
	std::vector<const float *> smalls_;
	std::vector<uint32_t> colors_;
	std::vector<Lamp> found_;
	std::vector<RexNode> tree_;
	std::vector<Box> boxes_;
	std::vector<RexVec> points_;
	std::vector<float> dists_;
	Sun suns_[8]{};
	int sunCount_ = 0;
	uint32_t frame_ = 1;
};

inline int RexTree::BuildNode(int lo, int hi) {
	const int at = (int)tree_.size();
	RexBox all, mids;
	for (int i = lo; i < hi; i++) {
		all.Grow(boxes_[i].lo, boxes_[i].hi);
		mids.Grow(boxes_[i].mid, boxes_[i].mid);
	}
	tree_.push_back({ all.lo, 0.0f, all.hi, -1.0f });
	if (hi - lo <= LEAF) {
		tree_[at].leaf = (float)(lo * 8 + hi - lo);
	} else {
		// Where to cut: the place that leaves the smallest boxes, among a few along the longest side.
		const RexVec size = mids.hi - mids.lo;
		const int axis = size.x >= size.y && size.x >= size.z ? 0 : size.y >= size.z ? 1 : 2;
		const auto on = [axis](const RexVec &v) { return axis == 0 ? v.x : axis == 1 ? v.y : v.z; };
		const float from = on(mids.lo), k = BINS * 0.9999f / std::max(on(size), 1e-20f);
		int mid = lo;
		if (on(size) > 0.0f && hi - lo <= 128) {
			const float half = (on(mids.lo) + on(mids.hi)) * 0.5f;
			// Few left: cutting through the middle is as good, and quicker.
			mid = (int)(std::partition(boxes_.begin() + lo, boxes_.begin() + hi, [&](const Box &b) { return on(b.mid) < half; }) - boxes_.begin());
		} else if (on(size) > 0.0f) {
			RexBox bins[BINS];
			int count[BINS]{};
			for (int i = lo; i < hi; i++) {
				const int b = (int)((on(boxes_[i].mid) - from) * k);
				bins[b].Grow(boxes_[i].lo, boxes_[i].hi);
				count[b]++;
			}
			float right[BINS];
			RexBox sum;
			for (int i = BINS - 1, n = 0; i > 0; i--) {
				sum.Grow(bins[i].lo, bins[i].hi);
				n += count[i];
				right[i] = n ? sum.Side() * n : 0.0f;
			}
			sum = RexBox();
			float best = 1e38f;
			int cut = 1;
			for (int i = 1, n = 0; i < BINS; i++) {
				sum.Grow(bins[i - 1].lo, bins[i - 1].hi);
				n += count[i - 1];
				const float cost = (n ? sum.Side() * n : 0.0f) + right[i];
				if (n && n < hi - lo && cost < best) {
					best = cost;
					cut = i;
				}
			}
			mid = (int)(std::partition(boxes_.begin() + lo, boxes_.begin() + hi, [&](const Box &b) { return (int)((on(b.mid) - from) * k) < cut; }) - boxes_.begin());
		}
		if (mid == lo || mid == hi) {
			mid = (lo + hi) / 2;
		}
		BuildNode(lo, mid);
		BuildNode(mid, hi);
	}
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
	boxes_.clear();
	for (const Draw &d : draws_) {
		// The sky is a box or a dome around the camera, far from it on every side.
		const bool around = d.lo.x < 0.0f && d.hi.x > 0.0f && d.lo.y < 0.0f && d.hi.y > 0.0f && d.lo.z < 0.0f && d.hi.z > 0.0f;
		if (d.group != group || (around && d.near2 > mid2 * 9.0f)) {
			continue;
		}
		for (int i = d.first; i < d.first + d.count; i++) {
			const RexTri &t = tris_[i];
			RexBox b;
			b.Grow(t.v, t.v);
			b.Grow(t.v + t.a, t.v + t.a);
			b.Grow(t.v + t.b, t.v + t.b);
			// Games do send broken numbers now and then.
			if (!(b.hi.x - b.lo.x < 1e15f && b.hi.y - b.lo.y < 1e15f && b.hi.z - b.lo.z < 1e15f) || !(fabsf(t.v.x) + fabsf(t.v.y) + fabsf(t.v.z) < 1e15f) || !(RexDot(t.a, t.a) + RexDot(t.b, t.b) < 1e30f)) {
				continue;
			}
			boxes_.push_back({ b.lo, b.hi, (b.lo + b.hi) * 0.5f, i });
		}
	}
	const int n = (int)boxes_.size();
	if (n < 4) {
		return false;
	}
	tree_.clear();
	BuildNode(0, n);
	sorted_.resize(n);
	for (int i = 0; i < n; i++) {
		sorted_[i] = tris_[boxes_[i].which];
	}

	nodes = (int)tree_.size();
	const int pictures = nodes * 2 + LAMPS * 2 + n * TRIANGLE;
	rows = (pictures + (int)smalls_.size() * SMALL * SMALL / 4 + WIDTH - 1) / WIDTH;
	texels.resize((size_t)rows * WIDTH * 4);
	memcpy(texels.data(), tree_.data(), nodes * sizeof(RexNode));
	float *t = texels.data() + nodes * 8;
	FindLamps(t);
	t += LAMPS * 8;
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

// What's as bright as can be on every side, in a place that isn't: that shines on its own. What the game's light falls on is
// dark on the other side, and a white wall only faces one way.
inline void RexTree::FindLamps(float *out) {
	lamps = 0;
	memset(out, 0, LAMPS * 8 * sizeof(float));
	found_.clear();
	float light = 0.0f, all = 0.0f;
	for (const RexTri &t : sorted_) {
		const uint32_t a = (uint32_t)(t.color < 0.0f ? -t.color - 1.0f : t.color), b = t.small < 0 ? 0xFFFFFF : colors_[t.small];
		const RexVec c = { (a & 255) * (b & 255) / 65025.0f, ((a >> 8) & 255) * ((b >> 8) & 255) / 65025.0f, ((a >> 16) & 255) * ((b >> 16) & 255) / 65025.0f };
		const RexVec n = RexCross(t.a, t.b);
		const float area = sqrtf(RexDot(n, n)) * 0.5f, lum = c.x * 0.299f + c.y * 0.587f + c.z * 0.114f;
		const RexVec mid = t.v + (t.a + t.b) * 0.3333f;
		const float weight = area / (1.0f + RexDot(mid, mid) / (scale * scale));
		light += lum * weight;
		all += weight;
		if (std::max(c.x, std::max(c.y, c.z)) < 0.95f || lum < 0.45f || area > scale * scale * 0.1f) {
			continue;
		}
		Lamp *to = nullptr;
		for (Lamp &l : found_) {
			const RexVec d = mid - l.mid * (1.0f / l.area);
			const float reach = scale * 0.06f + sqrtf(l.area) * 0.8f;
			if (RexDot(d, d) < reach * reach) {
				to = &l;
				break;
			}
		}
		if (!to) {
			if (found_.size() >= 64) {
				continue;
			}
			found_.push_back({});
			to = &found_.back();
		}
		to->mid = to->mid + mid * area;
		to->color = to->color + c * area;
		to->face = to->face + n * 0.5f;
		to->area += area;
	}
	const float dark = all > 0.0f ? std::min(1.0f, std::max(0.0f, (0.6f - light / all) * 4.0f)) : 0.0f;
	if (dark <= 0.0f) {
		return;
	}
	for (Lamp &l : found_) {
		const float k = l.area > 0.0f ? 1.0f / l.area : 0.0f;
		l.radius = sqrtf(l.area * 0.0796f);
		l.mid = l.mid * k;
		l.color = l.color * (k * dark);
		l.rank = sqrtf(RexDot(l.face, l.face)) * k > 0.65f || l.radius > scale * 0.2f || l.radius < scale * 0.004f ? 0.0f : l.radius / (sqrtf(RexDot(l.mid, l.mid)) + scale * 0.2f);
	}
	std::sort(found_.begin(), found_.end(), [](const Lamp &a, const Lamp &b) { return a.rank > b.rank; });
	for (const Lamp &l : found_) {
		if (l.rank <= 0.0f || lamps == LAMPS) {
			break;
		}
		const float o[8] = { l.mid.x, l.mid.y, l.mid.z, l.radius, l.color.x, l.color.y, l.color.z, 0.0f };
		memcpy(out + lamps * 8, o, sizeof(o));
		lamps++;
	}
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
