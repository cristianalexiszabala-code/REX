// REX: los sombreadores de la luz con rayos, los mismos para todos nuestros motores (PSREX y PS2REX). armar.sh copia este
// archivo dentro del código de cada motor. Cada texto es el cuerpo de un sombreador; quien lo usa pone antes:
//   tex, prof, rays (texturas), v_texcoord, TEX(t, q), DIST(q) = distancia a la cámara, FOG(z) y los vec4 de RexUB.
// Firmado: CAZU
#pragma once

struct RexUB {
	float proj[4];  // dist, shift, tangent of half the view: x, y
	float size[4];  // of the rays image and of the game's
	float how[4];  // strength of shadow and of light, rays per point, steps of each
	float up[4];  // the world's up, strength of the mirror
	float fog[4];  // end, slope (0 = none), strength of the detail, buffer pixels per game pixel
	float geo[4];  // nodes of the tree, lamps, a number that changes each frame, rays of each kind
	float sun[4];  // toward the sun, strength of its light
	float far_[4];  // size of the scene, 1 / images side by side, 1 or 2 if there's a frame before (which half of the points goes now), strength of the shadows
	float back[3][4];  // from this camera to the one of the frame before
	float before[4];  // half of the view and size of the scene then, how big a step of the depth is
};

// How much each level of the detail pushes; from 10 up, it also gives the surfaces relief.
static inline float RexDetail(int level) { return level <= 0 ? 0.0f : level == 1 ? 0.7f : level == 2 ? 1.3f : 11.3f; }
// Pixels per ray along a side. Past twice the size of the game more rays don't show, and they cost a lot.
static inline int RexPerRay(int scale) { return scale <= 1 ? 1 : scale <= 3 ? 2 : scale <= 5 ? 3 : 4; }

// Shared by the rays and the mirror: the point and the way its surface faces.
static const char * const rexPointFs = R"(
#define POS(q, z) vec3(((q) * 2.0 - 1.0) * u_proj.zw * (z), z)
  vec2 px = 1.0 / u_size.zw;
  // The middle of a game pixel: at half size v_texcoord falls on the corner of four.
  vec2 uv = (floor(v_texcoord * u_size.zw + 0.25) + 0.5) * px;
  float z = DIST(uv);
  vec4 outColor = vec4(0.0, 0.0, 0.0, 0.0);
  if (z < 90000.0 && FOG(z) > 0.0) {
    vec3 p = POS(uv, z);
    vec2 dx = vec2(px.x, 0.0);
    vec2 dy = vec2(0.0, px.y);
    vec3 l = p - POS(uv - dx, DIST(uv - dx));
    vec3 r = POS(uv + dx, DIST(uv + dx)) - p;
    vec3 b = p - POS(uv - dy, DIST(uv - dy));
    vec3 t = POS(uv + dy, DIST(uv + dy)) - p;
    vec3 sx = abs(l.z) < abs(r.z) ? l : r;
    vec3 sy = abs(b.z) < abs(t.z) ? b : t;
    vec3 n = normalize(cross(sx, sy));
    // What one pixel of a slanted surface can be off by, plus the steps of the depth itself: not a hit.
    float slack = z * 0.002 + min(abs(sx.z) + abs(sy.z), z * 0.05) * 1.5 + 2.0 * z * z * u_before.w / abs(u_proj.x);
    if (dot(n, p) > 0.0) n = -n;
)";

static const char * const rexRaysFs = R"(
    vec3 a = normalize(abs(n.x) > 0.7 ? cross(n, vec3(0.0, 1.0, 0.0)) : cross(n, vec3(1.0, 0.0, 0.0)));
    vec3 c = cross(n, a);
    vec2 cell = mod(floor(gl_FragCoord.xy), 4.0);
    float turn = mod(cell.x * 5.0 + cell.y * 7.0 + floor(cell.y * 0.5) * 2.0, 16.0) / 16.0;
    float start = mod(cell.x * 3.0 + cell.y * 9.0, 16.0) / 16.0;
    float reach = z * 0.28;
    for (int i = 0; i < int(u_how.z); i++) {
      float f = (float(i) + turn) * 6.28318 / u_how.z;
      float u = fract(start + float(i) * 0.618);
      vec3 d = (a * cos(f) + c * sin(f)) * sqrt(u) + n * sqrt(1.0 - u);
      for (int j = 0; j < int(u_how.w); j++) {
        float k = (float(j) + 0.3 + 0.7 * start) / u_how.w;
        float s = reach * k * k;
        vec3 q = p + n * slack + d * s;
        if (q.z <= 0.0) break;
        vec2 w = q.xy / (u_proj.zw * q.z) * 0.5 + 0.5;
        if (w.x < 0.0 || w.y < 0.0 || w.x > 1.0 || w.y > 1.0) break;
        float g = q.z - DIST(w);
        if (g > slack && g < reach * 0.3 + s) {
          outColor += vec4(TEX(tex, w).rgb, 1.0) * (1.0 - k * k);
          break;
        }
      }
    }
    outColor *= FOG(z) / u_how.z;
  }
)";

static const char * const rexMirrorFs = R"(
    float flat_ = smoothstep(0.88, 0.97, dot(n, u_up.xyz));
    if (flat_ > 0.0) {
      vec3 e = normalize(p);
      vec3 d = reflect(e, u_up.xyz);
      float edge = 1.0 - max(dot(-e, u_up.xyz), 0.0);
      float shine = 0.15 + 0.85 * edge * edge * edge;
      float before = 0.0;
      vec2 w = uv;
      float hit = 0.0;
      for (int j = 1; j <= 24; j++) {
        float k = float(j) / 24.0;
        float s = z * 2.0 * k * k;
        vec3 q = p + u_up.xyz * slack + d * s;
        if (q.z <= 0.0) break;
        w = q.xy / (u_proj.zw * q.z) * 0.5 + 0.5;
        if (w.x < 0.0 || w.y < 0.0 || w.x > 1.0 || w.y > 1.0) break;
        float g = q.z - DIST(w);
        if (g > slack) {
          if (g > (s - before) * 1.5 + z * 0.08) continue;
          float near = before;
          float far = s;
          for (int i = 0; i < 4; i++) {
            float m = (near + far) * 0.5;
            q = p + u_up.xyz * slack + d * m;
            w = q.xy / (u_proj.zw * q.z) * 0.5 + 0.5;
            if (q.z - DIST(w) > slack) far = m; else near = m;
          }
          hit = 1.0 - k * k;
          break;
        }
        before = s;
        // Nothing in the way up to the last step and the sky behind: the floor shows the sky.
        if (j == 24 && DIST(w) > 90000.0) hit = 0.5;
      }
      vec2 rim = smoothstep(vec2(0.0, 0.0), vec2(0.08, 0.08), w) * smoothstep(vec2(0.0, 0.0), vec2(0.08, 0.08), 1.0 - w);
      hit *= flat_ * shine * rim.x * rim.y * FOG(z);
      outColor = vec4(TEX(tex, w).rgb * hit, hit);
    }
  }
)";

static const char * const rexLitFs = R"(
#define LUM(c) dot((c), vec3(0.299, 0.587, 0.114))
  vec2 uv = v_texcoord;
  vec4 outColor = TEX(tex, uv);
  float z = DIST(uv);
  float fog = FOG(z);
  if (z < 90000.0 && fog > 0.0) {
    if (u_fog.z > 0.0) {
      float own = LUM(outColor.rgb);
      float base = own;
      float total = 1.0;
      for (int i = 0; i < 12; i++) {
        float f = float(i) * 2.39996;
        vec2 q = uv + vec2(cos(f), sin(f)) * (1.0 + 0.45 * float(i)) * u_fog.w / u_size.zw;
        float w = max(0.0, 1.0 - abs(DIST(q) - z) / (z * 0.04));
        base += LUM(TEX(tex, q).rgb) * w;
        total += w;
      }
      float d = own - base / total;
      // Strong edges are already clear: the push is for what is faint.
      d *= mod(u_fog.z, 10.0) * fog / (1.0 + 14.0 * abs(d));
      outColor.rgb = clamp(outColor.rgb * (1.0 + d / (own + 0.08)), 0.0, 1.0);
    }
  }
  float reached = 0.0;
  if (u_how.x > 0.0 || u_up.w > 0.0 || u_sun.w > 0.0) {
    bool solid = z < 90000.0 && fog > 0.0;
    vec4 sum = vec4(0.0, 0.0, 0.0, 0.0);
    vec4 shine = sum;
    float dark = 0.0;
    float open = 0.0;
    float total = 0.0001;
    float air = 0.0;
    float airs = 0.0001;
    for (int i = 0; i < 4; i++) {
      for (int j = 0; j < 4; j++) {
        vec2 q = uv + (vec2(float(i), float(j)) - 1.5) / u_size.xy;
        float away = abs(DIST(q) - z) / z;
        float w = max(0.0, 1.0 - away / 0.03);
        q.x = clamp(q.x, 0.5 / u_size.x, 1.0 - 0.5 / u_size.x) * u_far.y;
        if (u_sun.w > 0.0) {
          vec2 beam = TEX(rays, q + vec2(u_far.y * 3.0, 0.0)).rg;
          float wide = max(0.01, 1.0 - away / 0.1);
          air += beam.r * wide;
          airs += wide;
          open += beam.g * w;
        }
        if (solid && w > 0.0) {
          sum += TEX(rays, q) * w;
          if (u_up.w > 0.0) shine += TEX(rays, q + vec2(u_far.y, 0.0)) * w;
          if (u_sun.w > 0.0) dark += TEX(rays, q + vec2(u_far.y * 2.0, 0.0)).r * w;
          total += w;
        }
      }
    }
    if (solid) {
      sum /= total;
      shine *= u_up.w / total;
      // Outdoors the sun takes light away where it doesn't reach; indoors it adds it where it comes in.
      outColor.rgb *= 1.0 - dark / total * u_far.w * fog;
      outColor.rgb *= 1.0 + max(open - dark, 0.0) / total * (u_sun.w - u_far.w) * vec3(1.5, 1.35, 1.1) * fog;
      outColor.rgb = outColor.rgb * (1.0 - sum.a * u_how.x) + outColor.rgb * sum.rgb * u_how.y;
      // What's pale is smoother than the joints and the dirt: it reflects more.
      shine *= 0.45 + 0.9 * LUM(outColor.rgb);
      outColor.rgb = outColor.rgb * (1.0 - shine.a) + shine.rgb;
      reached = 1.0 - dark / total;
    }
    if (u_sun.w > 0.0) {
      // Dust shines the most when looking toward the sun.
      float look = dot(normalize(vec3((uv * 2.0 - 1.0) * u_proj.zw, 1.0)), u_sun.xyz);
      // Indoors the little that comes in stands out; outdoors it would be a fog over everything.
      float glow = 0.03 + 1.2 * (u_sun.w - u_far.w) * (u_sun.w - u_far.w) + 0.25 * pow(max(look * 0.5 + 0.5, 0.0), 4.0);
      outColor.rgb += (1.0 - outColor.rgb) * vec3(1.0, 0.9, 0.72) * (air / airs * glow);
    }
  }
  if (u_fog.z > 5.0 && z < 90000.0 && fog > 0.0) {
#define PLACE(q) vec3(((q) * 2.0 - 1.0) * u_proj.zw * DIST(q), DIST(q))
    // Relief: in a texture what's pale tends to stick out and what's dark to be a joint. Its slopes turn toward the light or away.
    vec2 dx = vec2(u_fog.w / u_size.z, 0.0);
    vec2 dy = vec2(0.0, u_fog.w / u_size.w);
    vec3 p = PLACE(uv);
    vec3 l = p - PLACE(uv - dx);
    vec3 r = PLACE(uv + dx) - p;
    vec3 b = p - PLACE(uv - dy);
    vec3 t = PLACE(uv + dy) - p;
    vec3 sx = abs(l.z) < abs(r.z) ? l : r;
    vec3 sy = abs(b.z) < abs(t.z) ? b : t;
    vec3 n = normalize(cross(sx, sy));
    if (dot(n, p) > 0.0) n = -n;
    // Only within the same surface: an edge between two things isn't relief.
    float same = step(max(max(abs(l.z), abs(r.z)), max(abs(b.z), abs(t.z))), z * 0.03);
    // Nor is the corner where two walls meet.
    same *= 1.0 - smoothstep(0.0015, 0.004, max(abs(l.z - r.z), abs(b.z - t.z)) / z);
    vec2 slope = vec2(LUM(TEX(tex, uv + dx).rgb) - LUM(TEX(tex, uv - dx).rgb), LUM(TEX(tex, uv + dy).rgb) - LUM(TEX(tex, uv - dy).rgb));
    // A step of 1/31 is only a console that has few colors: those bands aren't relief.
    float steep = length(slope);
    slope = slope * 7.0 / (1.0 + 7.0 * steep) * smoothstep(0.035, 0.09, steep) * same * fog;
    vec3 m = normalize(n - normalize(sx) * slope.x - normalize(sy) * slope.y);
    vec3 eye = -normalize(p);
    vec3 light = u_sun.w > 0.0 ? u_sun.xyz : normalize(u_up.xyz + eye * 0.5);
    outColor.rgb *= clamp(1.0 + 0.8 * (dot(m, light) - dot(n, light)), 0.45, 1.6);
    // And it shines where the light bounces toward the eye.
    float spark = pow(max(dot(m, normalize(light + eye)), 0.0), 36.0) * max(dot(n, light), 0.0);
    outColor.rgb += (1.0 - outColor.rgb) * spark * 0.7 * reached * u_far.w * fog;
  }
)";

// A ray against the tree: how far it got (or `reach`), which way what it hit faces, and its color.
static const char * const rexTraceFunctions = R"(
#define GEO(i) texelFetch(rays, ivec2((i) & 1023, (i) >> 10), 0)
#define TRIANGLE 5
#define LAMPS 8
// The texture of a triangle where it was hit. Below zero, a hole.
float rexTexel(int from, ivec2 q) {
  q &= 31;
  int i = q.y * 32 + q.x;
  return GEO(from + (i >> 2))[i & 3];
}
vec3 rexUnpack(float c) {
  c = c < 0.0 ? -c - 1.0 : c;
  return vec3(mod(c, 256.0), mod(floor(c / 256.0), 256.0), floor(c / 65536.0)) / 255.0;
}
vec2 rexCoords(int at, vec2 b) {
  vec4 t = GEO(at + 3);
  return (t.xy + t.zw * b.x + GEO(at + 4).xy * b.y) * 32.0;
}
float rexTrace(vec3 o, vec3 d, float reach, int nodes, int tris, bool any, out vec3 face, out vec3 color) {
  vec3 q = 1.0 / mix(d, vec3(0.0000001, 0.0000001, 0.0000001), vec3(lessThan(abs(d), vec3(0.0000001, 0.0000001, 0.0000001))));
  float best = reach;
  float paint = 0.0;
  int which = -1;
  vec2 where_ = vec2(0.0, 0.0);
  face = -d;
  int i = 0;
  for (int guard = 0; guard < 700; guard++) {
    if (i >= nodes) break;
    vec4 lo = GEO(i * 2);
    vec4 hi = GEO(i * 2 + 1);
    vec3 t0 = (lo.xyz - o) * q;
    vec3 t1 = (hi.xyz - o) * q;
    vec3 a = min(t0, t1);
    vec3 b = max(t0, t1);
    if (max(max(a.x, a.y), max(a.z, 0.0)) > min(min(b.x, b.y), min(b.z, best))) {
      i = int(lo.w);
      continue;
    }
    if (hi.w >= 0.0) {
      int leaf = int(hi.w);
      int first = leaf >> 3;
      int count = leaf & 7;
      for (int j = 0; j < count; j++) {
        int at = tris + (first + j) * TRIANGLE;
        vec4 v = GEO(at);
        vec4 e_ = GEO(at + 1);
        vec3 e = e_.xyz;
        vec3 f = GEO(at + 2).xyz;
        vec3 p = cross(d, f);
        float det = dot(e, p);
        if (det == 0.0) continue;
        vec3 s = o - v.xyz;
        vec3 c = cross(s, e);
        float u = dot(s, p) / det;
        float w = dot(d, c) / det;
        float l = dot(f, c) / det;
        if (u >= 0.0 && w >= 0.0 && u + w <= 1.0 && l > 0.0 && l < best) {
          if (v.w < 0.0 && rexTexel(int(e_.w), ivec2(floor(rexCoords(at, vec2(u, w))))) < 0.0) continue;
          best = l;
          face = cross(e, f);
          paint = v.w;
          which = at;
          where_ = vec2(u, w);
          if (any) return best;
        }
      }
    }
    i++;
  }
  face = normalize(face);
  if (dot(face, d) > 0.0) face = -face;
  color = rexUnpack(paint);
  if (which >= 0) {
    int from = int(GEO(which + 1).w);
    if (from >= 0) {
      vec2 q = rexCoords(which, where_) - 0.5;
      ivec2 c = ivec2(floor(q));
      vec2 f = fract(q);
      color *= mix(mix(rexUnpack(rexTexel(from, c)), rexUnpack(rexTexel(from, c + ivec2(1, 0))), f.x),
        mix(rexUnpack(rexTexel(from, c + ivec2(0, 1))), rexUnpack(rexTexel(from, c + ivec2(1, 1))), f.x), f.y);
    }
  }
  return best;
}
)";

// Four images side by side: bounced light and how closed the place is; the mirror; the sun's shadow and the depth;
// how much of the air in front is in the sun, and what of it reaches the surface.
static const char * const rexPathFs = R"(
    // With a frame before to lean on, half of the points each time: the image that mixes them fills in the rest.
    bool skip = u_far.z > 0.5 && mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) != u_far.z - 1.0;
    vec3 bend = fwidth(n) * u_size.y / 272.0;
    // Neighbours and frames take numbers far from each other (Roberts' R2 sequence): less noise for the same rays.
    float turn = fract(dot(floor(gl_FragCoord.xy), vec2(0.754877, 0.569840)) + u_geo.z);
    float start = fract(dot(floor(gl_FragCoord.xy), vec2(0.569840, 0.754877)) * 1.618 + u_geo.z * 1.618);
    float skin = z * 0.0008 + 3.0 * z * z * u_before.w / abs(u_proj.x);  // Triangles are exact: close to them, what touches the ground is seen.
    vec3 o = p + n * skin;
    int nodes = int(u_geo.x);
    int lamps = int(u_geo.y);
    int tris = nodes * 2 + LAMPS * 2;
    int many = int(u_geo.w);
    bool best_ = u_geo.w > 1.5;
    vec3 face;
    vec3 paint;
    // What a hit looks like: the screen's own pixel if it's there, else its triangle's color in the sun.
#define SEEN(q, c, f) { vec3 h = (q); bool there = false; if (h.z > 0.0) { vec2 w = h.xy / (u_proj.zw * h.z) * 0.5 + 0.5; if (w.x > 0.0 && w.y > 0.0 && w.x < 1.0 && w.y < 1.0 && abs(DIST(w) - h.z) < h.z * 0.02 + slack) { c = TEX(tex, w).rgb; there = true; } } if (!there) { float lit = max(dot(f, u_sun.xyz), 0.0); vec3 off; vec3 more = vec3(0.45, 0.45, 0.45); if (best_) { vec3 from_ = h + (f) * (slack + u_far.x * 0.002); vec3 other; if (lit > 0.0 && rexTrace(from_, u_sun.xyz, u_far.x * 4.0, nodes, tris, true, off, other) < u_far.x * 4.0) lit = 0.0; vec3 go = normalize((f) + 0.95 * vec3(cos(turn * 6.28318) * sqrt(1.0 - start * start), sin(turn * 6.28318) * sqrt(1.0 - start * start), start * 2.0 - 1.0)); float len = rexTrace(from_, go, u_far.x, nodes, tris, false, off, other); if (len < u_far.x) more = other * (0.2 + 0.5 * max(dot(off, u_sun.xyz), 0.0)); else more = vec3(0.55, 0.6, 0.65); } c *= more + 0.55 * lit + 0.1; } }
    if (skip) {
    } else if (column < 0.5) {
      vec3 a = normalize(abs(n.x) > 0.7 ? cross(n, vec3(0.0, 1.0, 0.0)) : cross(n, vec3(1.0, 0.0, 0.0)));
      vec3 c = cross(n, a);
      float reach = u_far.x * 0.6;
      for (int i = 0; i < many; i++) {
        float f = (float(i) + turn) * 6.28318 / float(many);
        float u = fract(start + float(i) * 0.618);
        vec3 d = (a * cos(f) + c * sin(f)) * sqrt(u) + n * sqrt(1.0 - u);
        float l = rexTrace(o, d, reach, nodes, tris, false, face, paint);
        if (l < reach) {
          SEEN(o + d * l, paint, face)
          float k = 1.0 - l / reach;
          outColor += vec4(paint, 1.0) * k * k;
        }
      }
      outColor *= FOG(z) / float(many);
      if (lamps > 0) {
        // One lamp each time, and a different point of it: the frames add them up.
        int which = nodes * 2 + min(int(fract(start * 7.0 + turn) * float(lamps)), lamps - 1) * 2;
        vec4 lamp = GEO(which);
        vec3 glow = GEO(which + 1).rgb;
        float f = turn * 6.28318;
        float h = start * 2.0 - 1.0;
        vec3 to = lamp.xyz + vec3(cos(f) * sqrt(1.0 - h * h), sin(f) * sqrt(1.0 - h * h), h) * lamp.w * 0.7 - o;
        float far = length(to);
        to /= far;
        float facing = dot(n, to);
        if (facing > 0.0 && far > lamp.w * 1.3) {
          float near = far / (lamp.w * 8.0);
          float power = facing * float(lamps) / (0.15 + near * near);
          if (power > 0.02 && rexTrace(o, to, far - lamp.w * 1.25, nodes, tris, true, face, paint) >= far - lamp.w * 1.25) outColor.rgb += glow * 0.8 * min(power, 1.4) * FOG(z);
        }
      }
    } else if (column < 1.5) {
      // Round things don't count, not even their top.
      float flat_ = smoothstep(0.88, 0.97, dot(n, u_up.xyz)) * (1.0 - smoothstep(0.03, 0.08, length(bend)));
      if (flat_ > 0.0 && u_up.w > 0.0) {
        vec3 e = normalize(p);
        vec3 d = reflect(e, u_up.xyz);
        // No floor is a perfect mirror: the farther what it reflects, the blurrier.
        vec3 a = normalize(cross(d, vec3(0.31, 0.17, 0.93)));
        d = normalize(d + (a * cos(turn * 6.28318) + cross(d, a) * sin(turn * 6.28318)) * sqrt(start) * 0.03);
        float edge = 1.0 - max(dot(-e, u_up.xyz), 0.0);
        float reach = u_far.x * 8.0;
        float l = rexTrace(o, d, reach, nodes, tris, false, face, paint);
        float hit = 1.0;
        if (l < reach) {
          SEEN(o + d * l, paint, face)
        } else {
          // The sky, if that part of it is on screen.
          vec2 w = d.xy / (u_proj.zw * max(d.z, 0.0001)) * 0.5 + 0.5;
          hit = d.z > 0.0 && w.x > 0.0 && w.y > 0.0 && w.x < 1.0 && w.y < 1.0 && DIST(w) > 90000.0 ? 0.7 : 0.0;
          paint = TEX(tex, w).rgb;
        }
        hit *= flat_ * (0.15 + 0.85 * edge * edge * edge) * FOG(z);
        outColor = vec4(paint * hit, hit);
      }
    } else if (column < 2.5) {
      float facing = dot(n, u_sun.xyz);
      if (facing > 0.0 && u_sun.w > 0.0) {
        vec3 a = normalize(abs(u_sun.x) > 0.7 ? cross(u_sun.xyz, vec3(0.0, 1.0, 0.0)) : cross(u_sun.xyz, vec3(1.0, 0.0, 0.0)));
        vec3 c = cross(u_sun.xyz, a);
        float reach = u_far.x * 4.0;
        for (int i = 0; i < many; i++) {
          float f = (float(i) + turn) * 6.28318 / float(many);
          // The sun isn't a point: the farther what blocks it, the softer the edge.
          vec3 d = normalize(u_sun.xyz + (a * cos(f) + c * sin(f)) * sqrt(start) * 0.018);
          if (rexTrace(o, d, reach, nodes, tris, true, face, paint) < reach) outColor.r += 1.0 / float(many);
        }
        outColor.r *= smoothstep(0.0, 0.25, facing);
      }
    } else if (u_sun.w > 0.0) {
      // Less the shadow of the image before, it's the sun that does arrive.
      outColor.g = smoothstep(0.0, 0.25, dot(n, u_sun.xyz));
    }
  }
  // The sky isn't mixed with other frames: always the same half.
  if (column > 2.5 && u_sun.w > 0.0 && (u_far.z < 0.5 || mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) == (z < 90000.0 ? u_far.z - 1.0 : 0.0))) {
    // Somewhere along the way to each point: does the sun get there? The sky counts too, up to a distance.
    float turn = fract(dot(floor(gl_FragCoord.xy), vec2(0.754877, 0.569840)) + (z < 90000.0 ? u_geo.z : 0.0));
    float end = min(z, u_far.x * 3.0);
    vec3 way = POS(uv, 1.0);
    vec3 face;
    vec3 paint;
    int steps = z < 90000.0 && u_geo.w < 1.5 ? 1 : 2;
    for (int i = 0; i < steps; i++) {
      float s = end * (float(i) + turn) / float(steps);
      if (rexTrace(way * s, u_sun.xyz, u_far.x * 4.0, int(u_geo.x), int(u_geo.x) * 2 + LAMPS * 2, true, face, paint) >= u_far.x * 4.0) outColor.r += 1.0 / float(steps);
    }
    outColor.r *= 1.0 - exp(-end / u_far.x);
  } else if (column > 1.5) {
    // The sky always past everything else, whatever the units of the game.
    float deep = z < 90000.0 ? min(z / (z + u_far.x), 0.998) : 0.9995;
    outColor.gba = fract(deep * vec3(1.0, 255.0, 65025.0));
    outColor.gb -= outColor.ba / 255.0;
  }
)";

// Adds this frame's rays to those of the frames before, looked for where each point was then.
static const char * const rexMixFs = R"(
#define DEEP(c) (dot((c).gba, vec3(1.0, 1.0 / 255.0, 1.0 / 65025.0)))
  float column = floor(v_texcoord.x / u_far.y);
  vec2 uv = vec2(v_texcoord.x / u_far.y - column, v_texcoord.y);
  vec2 px = vec2(u_far.y, 1.0) / u_size.xy;
  vec4 outColor = TEX(tex, v_texcoord);
  float deep = DEEP(TEX(tex, vec2((uv.x + 2.0) * u_far.y, uv.y)));
  bool own = u_far.z < 0.5 || mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) == (deep < 0.999 ? u_far.z - 1.0 : 0.0);
  float left = (column + 0.5 / u_size.x) * u_far.y;
  float right = (column + 1.0 - 0.5 / u_size.x) * u_far.y;
  if (!own) {
    // Not traced this time: what its four neighbours on the same surface say.
    vec4 sum = vec4(0.0, 0.0, 0.0, 0.0);
    float total = 0.0001;
    for (int i = 0; i < 4; i++) {
      vec2 at = v_texcoord + (i < 2 ? vec2(float(i) * 2.0 - 1.0, 0.0) : vec2(0.0, float(i) * 2.0 - 5.0)) * px;
      at.x = clamp(at.x, left, right);
      float near = DEEP(TEX(tex, vec2(at.x + (2.0 - column) * u_far.y, at.y)));
      float w = max(0.001, 1.0 - abs(near - deep) * 40.0 / max(1.0 - deep, 0.001));
      sum += TEX(tex, at) * w;
      total += w;
    }
    sum /= total;
    if (column < 1.5 || column > 2.5) outColor = sum; else outColor.r = sum.r;
  }
  if (deep < 0.999) {
    vec4 mean = vec4(0.0, 0.0, 0.0, 0.0);
    vec4 wide = mean;
    float many = 0.0;
    // Bounced light, and light in the air, change slowly along a surface: each point leans on the ones around it.
    vec4 soft = mean;
    float softs = 0.0001;
    for (int y = -2; y <= 2; y++) {
      for (int x = -2; x <= 2; x++) {
        if ((((x + y) & 1) == 0) != own) continue;
        vec2 at = v_texcoord + vec2(float(x), float(y)) * px;
        at.x = clamp(at.x, left, right);
        vec4 c = TEX(tex, at);
        mean += c;
        wide += c * c;
        many += 1.0;
        if (column < 0.5 || column > 2.5) {
          float k = max(0.0, 1.0 - abs(DEEP(TEX(tex, vec2(at.x + (2.0 - column) * u_far.y, at.y))) - deep) * 100.0 / max(1.0 - deep, 0.001));
          soft += c * k;
          softs += k;
        }
      }
    }
    mean /= many;
    if (softs > 0.5) outColor = column < 0.5 ? soft / softs : vec4(soft.r / softs, outColor.gba);
    float z = deep * u_far.x / (1.0 - deep);
    vec4 p = vec4((uv * 2.0 - 1.0) * u_proj.zw * z, z, 1.0);
    vec3 q = vec3(dot(p, u_back0), dot(p, u_back1), dot(p, u_back2));
    vec2 w = q.xy / (u_before.xy * max(q.z, 0.0001)) * 0.5 + 0.5;
    if (u_far.z > 0.0 && q.z > 0.0 && w.x > 0.0 && w.y > 0.0 && w.x < 1.0 && w.y < 1.0) {
      w = (floor(w * u_size.xy) + 0.5) / u_size.xy;
      float then = DEEP(TEX(prof, vec2((w.x + 2.0) * u_far.y, w.y)));
      then = then * u_before.z / max(1.0 - then, 0.0001);
      if (abs(then - q.z) < q.z * 0.03) {
        // What the neighbours say now bounds what's remembered: things that move don't leave their shadow behind.
        // The air goes without: a thin ray may miss all of a point's neighbours in one frame.
        wide = column > 2.5 ? vec4(1.0, 1.0, 1.0, 1.0) : sqrt(max(wide / many - mean * mean, 0.0)) * 1.25 + 0.01;
        vec4 old = clamp(TEX(prof, vec2((w.x + column) * u_far.y, w.y)), mean - wide, mean + wide);
        // Eight bits lose small steps: a bit of noise when rounding keeps them.
        float noise = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233)) + u_geo.z * 6.28318) * 43758.5453);
        vec4 blend = floor(mix(old, outColor, column < 0.5 || column > 2.5 ? 0.12 : own ? 0.2 : 0.0) * 255.0 + noise) / 255.0;
        if (column < 1.5 || column > 2.5) outColor = blend; else outColor.r = blend.r;
      }
    }
  }
)";
