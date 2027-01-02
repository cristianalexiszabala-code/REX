// REX: sombras suaves, luz que rebota y reflejos con rayos para juegos de PC. Solo sabe lo que se ve: la imagen y a qué
// distancia está cada punto. Es la versión de pantalla de android/luz/RexSombras.h. No conoce la cámara del juego: las
// distancias van en «veces lo más cerca que dibuja», y todo se mide en proporción, así que no importa. Firmado: CAZU
#ifdef NUEVE
// DirectX 9: lo mismo con sus palabras. NR y NP (rayos y pasos) van fijos en cada nivel.
float4 tam : register(c0); float4 prof_t : register(c1); float4 cuanto : register(c2); float4 arriba : register(c3); float4 vista : register(c4);
sampler2D tex : register(s0); sampler2D prof : register(s1); sampler2D luz : register(s2); sampler2D espejo : register(s3);
#define LEER(u) tex2Dlod(prof, float4(u, 0, 0)).r
#define VER(t, u) tex2Dlod(t, float4(u, 0, 0))
#define BLANCO0 COLOR0
#define BLANCO1 COLOR1
float4 borde9 : register(c0);
struct P { float2 u : TEXCOORD0; };
struct PV { float4 p : POSITION; float2 u : TEXCOORD0; };
// En DirectX 9 el centro de un punto cae medio punto más allá.
PV vs(float4 v : POSITION) { PV o; o.p = float4(v.xy + borde9.xy, 0, 1); o.u = v.zw; return o; }
#define AQUI float2 xy : VPOS
#define XY floor(xy)
#else
cbuffer U : register(b0) {
  float4 tam;    // imagen de los rayos, pantalla
  float4 prof_t; // tamaño de la profundidad, paso de la profundidad, 1 = al revés (cerca = 1)
  float4 cuanto; // sombra, luz, reflejo, rayos
  float4 arriba; // hacia arriba, 1 = la imagen va en lineal
  float4 vista;  // media pantalla en x, y; pasos; sol de mediodía (0 = no)
};
Texture2D<float4> tex : register(t0);
#ifdef MUESTRAS
Texture2DMS<float> prof : register(t1);
#define LEER(u) prof.Load(int2(clamp((u) * prof_t.xy, float2(0, 0), prof_t.xy - 1.0)), 0)
#else
Texture2D<float> prof : register(t1);
#define LEER(u) prof.Load(int3(clamp((u) * prof_t.xy, float2(0, 0), prof_t.xy - 1.0), 0))
#endif
Texture2D<float4> luz : register(t2);
Texture2D<float4> espejo : register(t3);
SamplerState suave : register(s0);
#define VER(t, u) t.SampleLevel(suave, u, 0)
#define BLANCO0 SV_Target0
#define BLANCO1 SV_Target1
struct P { float2 u : TEXCOORD; };
struct PV { float2 u : TEXCOORD; float4 p : SV_Position; };
PV vs(uint i : SV_VertexID) { PV o; o.u = float2((i << 1) & 2, i & 2); o.p = float4(o.u * float2(2, -2) + float2(-1, 1), 0, 1); return o; }
#define AQUI float4 xy : SV_Position
#define XY floor(xy.xy)
#define NR (int)cuanto.w
#define NP (int)vista.z
#endif

static const float CIELO = 90000.0;
float lejos(float2 u) {
  float d = LEER(u);
  float c = prof_t.w > 0.5 ? d : 1.0 - d;
  return c <= prof_t.z * 2.0 ? 100000.0 : 1.0 / c;
}
// La niebla de cada juego no se sabe: lo de muy lejos se deja como está.
float cerca(float z) { return 1.0 - smoothstep(400.0, 1500.0, z); }
float3 lugar(float2 u, float z) { return float3((u.x * 2.0 - 1.0) * vista.x * z, (1.0 - u.y * 2.0) * vista.y * z, z); }
float2 donde(float3 q) { return float2(q.x / (vista.x * q.z) * 0.5 + 0.5, 0.5 - q.y / (vista.y * q.z) * 0.5); }
bool fuera(float2 w) { return w.x < 0.0 || w.y < 0.0 || w.x > 1.0 || w.y > 1.0; }
float brillo(float3 c) { return dot(c, float3(0.299, 0.587, 0.114)); }
float3 color(float2 u) { float3 c = saturate(VER(tex, u).rgb); return arriba.w > 0.5 ? sqrt(c) : c; }

// Hacia dónde mira la superficie de ese punto, y cuánto puede engañar un solo punto de una superficie de lado.
float3 cara(float2 u, float3 p, out float margen) {
  float2 dx = float2(1.0 / prof_t.x, 0), dy = float2(0, 1.0 / prof_t.y);
  float3 l = p - lugar(u - dx, lejos(u - dx)), r = lugar(u + dx, lejos(u + dx)) - p;
  float3 t = p - lugar(u - dy, lejos(u - dy)), b = lugar(u + dy, lejos(u + dy)) - p;
  float3 sx = abs(l.z) < abs(r.z) ? l : r, sy = abs(t.z) < abs(b.z) ? t : b;
  float3 n = normalize(cross(sx, sy));
  if (dot(n, p) > 0.0) n = -n;
  margen = p.z * 0.002 + min(abs(sx.z) + abs(sy.z), p.z * 0.05) * 1.5 + 2.0 * p.z * p.z * prof_t.z;
  return n;
}

struct Dos { float4 luz : BLANCO0; float4 espejo : BLANCO1; };
Dos rayos(P i, AQUI) {
  Dos o;
  o.luz = float4(0, 0, 0, 0); o.espejo = float4(0, 0, 0, 0);
  float2 u = (floor(i.u * prof_t.xy) + 0.5) / prof_t.xy;
  float z = lejos(u), cer = cerca(z);
  if (z < CIELO && cer > 0.0) {
    float3 p = lugar(u, z);
    float margen;
    float3 n = cara(u, p, margen);
    float3 a = normalize(abs(n.x) > 0.7 ? cross(n, float3(0, 1, 0)) : cross(n, float3(1, 0, 0)));
    float3 c = cross(n, a);
    float2 celda = fmod(XY, 4.0);
    float giro = fmod(celda.x * 5.0 + celda.y * 7.0 + floor(celda.y * 0.5) * 2.0, 16.0) / 16.0;
    float ini = fmod(celda.x * 3.0 + celda.y * 9.0, 16.0) / 16.0;
    float alcance = z * 0.28;
    [loop] for (int k = 0; k < NR; k++) {
      float f = ((float)k + giro) * 6.28318 / cuanto.w;
      float v = frac(ini + (float)k * 0.618);
      float3 d = (a * cos(f) + c * sin(f)) * sqrt(v) + n * sqrt(1.0 - v);
      bool sigue = true;
      [loop] for (int j = 0; j < NP; j++) {
        if (!sigue) break;
        float h = ((float)j + 0.3 + 0.7 * ini) / vista.z;
        float s = alcance * h * h;
        float3 q = p + n * margen + d * s;
        float2 w = donde(q);
        if (q.z <= 0.0 || fuera(w)) sigue = false;
        else {
          float g = q.z - lejos(w);
          if (g > margen && g < alcance * 0.3 + s) {
            float3 t = color(w);
            // Lo que brilla de verdad (lámparas, fuego, pantallas) alumbra más.
            o.luz += float4(t * (1.0 + 3.0 * smoothstep(0.75, 1.0, brillo(t))), 1.0) * (1.0 - h * h);
            sigue = false;
          }
        }
      }
    }
    o.luz *= cer / cuanto.w;
    // El sol de mediodía, para los juegos que no traen sombras: viene de arriba y así no gira con la cámara, que no se conoce.
    if (vista.w > 0.0) {
      float tapa = 0.0, largo = z * 0.7;
      [loop] for (int r = 0; r < 3; r++) {
        float f = ((float)r + giro) * 2.0944;
        float3 d = normalize(arriba.xyz + (float3(1, 0, 0) * cos(f) + cross(arriba.xyz, float3(1, 0, 0)) * sin(f)) * 0.22);
        bool sigue = true;
        [loop] for (int j = 0; j < 14; j++) {
          if (!sigue) break;
          float h = ((float)j + 0.3 + 0.7 * ini) / 14.0, s = largo * h * h;
          float3 q = p + n * margen + d * s;
          float2 w = donde(q);
          if (q.z <= 0.0 || fuera(w)) sigue = false;
          else {
            float g = q.z - lejos(w);
            if (g > margen && g < z * 0.06 + s * 0.4) { tapa += 1.0 - h * h * h; sigue = false; }
          }
        }
      }
      // Lo que mira hacia arriba recibe el sol; las paredes, menos.
      float sol = max(tapa / 3.0, 0.55 * (1.0 - smoothstep(-0.2, 0.8, dot(n, arriba.xyz))));
      o.luz.a += (1.0 - o.luz.a) * 0.6 * sol * vista.w * cer;
    }
    float piso = smoothstep(0.9, 0.98, dot(n, arriba.xyz)) * cuanto.z;
    if (piso > 0.0) {
      float3 e = normalize(p), d = reflect(e, arriba.xyz);
      float borde = 1.0 - max(dot(-e, arriba.xyz), 0.0), lustre = 0.12 + 0.88 * borde * borde * borde;
      float antes = 0.0, hay = 0.0;
      float2 w = u;
      bool sigue = true;
      [loop] for (int j = 1; j <= 24; j++) {
        if (!sigue) break;
        float h = ((float)j - 0.5 * ini) / 24.0, s = z * 2.0 * h * h;
        float3 q = p + arriba.xyz * margen + d * s;
        w = donde(q);
        if (q.z <= 0.0 || fuera(w)) sigue = false;
        else {
          float g = q.z - lejos(w);
          if (g > margen && g <= (s - antes) * 1.5 + z * 0.08) {
            float m0 = antes, m1 = s;
            [loop] for (int m = 0; m < 4; m++) {
              float mm = (m0 + m1) * 0.5;
              q = p + arriba.xyz * margen + d * mm;
              w = donde(q);
              if (q.z - lejos(w) > margen) m1 = mm; else m0 = mm;
            }
            hay = 1.0 - h * h;
            sigue = false;
          } else if (g <= margen) antes = s;
        }
      }
      float2 orilla = smoothstep(0.0, 0.08, w) * smoothstep(0.0, 0.08, 1.0 - w);
      hay *= piso * lustre * orilla.x * orilla.y * cer;
      if (hay > 0.0) o.espejo = float4(color(w) * hay, hay);
    }
  }
  return o;
}

float4 junta(P i) : BLANCO0 {
  float4 pura = VER(tex, i.u);
  float3 c = saturate(pura.rgb);
  if (arriba.w > 0.5) c = sqrt(c);
  float z = lejos(i.u);
  if (z >= CIELO || cerca(z) <= 0.0) return pura;
  float4 s = float4(0, 0, 0, 0), e = float4(0, 0, 0, 0);
  float total = 0.0001;
  [loop] for (int x = 0; x < 4; x++) {
    [loop] for (int y = 0; y < 4; y++) {
      float2 q = i.u + (float2(x, y) - 1.5) / tam.xy;
      float w = max(0.0, 1.0 - abs(lejos(q) - z) / (z * 0.03));
      s += VER(luz, q) * w;
      e += VER(espejo, q) * w;
      total += w;
    }
  }
  s /= total;
  e *= (0.45 + 0.9 * brillo(c)) / total;
  c = c * (1.0 - s.a * cuanto.x) + c * s.rgb * cuanto.y;
  c = saturate(c * (1.0 - e.a) + e.rgb);
  return float4(arriba.w > 0.5 ? c * c : c, pura.a);
}

// Una imagen chica con las caras, para que REX deduzca dónde está el piso.
float4 caras(P i) : BLANCO0 {
  float2 u = (floor(i.u * prof_t.xy) + 0.5) / prof_t.xy;
  float z = lejos(u), m;
  if (z >= CIELO) return float4(0, 0, 0, 0);
  return float4(cara(u, lugar(u, z), m), 1.0);
}

#ifdef NUEVE
// Una profundidad que el juego va a borrar se guarda aparte.
float4 copia(P i) : COLOR0 { return LEER(i.u).xxxx; }
#endif
