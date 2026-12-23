#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vorbis/vorbisfile.h>
#include "sndfile.h"

struct rex_sonido {
	SF_VIRTUAL_IO io;
	void *dato;
	FILE *f;
	int ogg, canales, bits, flotante, bloque;
	OggVorbis_File vf;
	sf_count_t inicio, cuadros, pos;
};

static sf_count_t f_largo(void *d) { long p = ftell(d); fseek(d, 0, SEEK_END); long n = ftell(d); fseek(d, p, SEEK_SET); return n; }
static sf_count_t f_ir(sf_count_t p, int de, void *d) { fseek(d, (long)p, de); return ftell(d); }
static sf_count_t f_leer(void *b, sf_count_t n, void *d) { return fread(b, 1, n, d); }
static sf_count_t f_donde(void *d) { return ftell(d); }

static size_t v_leer(void *b, size_t t, size_t n, void *d) { SNDFILE *s = d; return t ? s->io.read(b, t * n, s->dato) / t : 0; }
static int v_ir(void *d, ogg_int64_t p, int de) { SNDFILE *s = d; s->io.seek(p, de, s->dato); return 0; }
static long v_donde(void *d) { SNDFILE *s = d; return (long)s->io.tell(s->dato); }

static uint32_t u32(const uint8_t *b) { return b[0] | b[1] << 8 | b[2] << 16 | (uint32_t)b[3] << 24; }

static int abrir_wav(SNDFILE *s, SF_INFO *info)
{
	sf_count_t total = s->io.get_filelen(s->dato), p = 12;
	uint8_t c[8], f[40];
	int formato = 0;
	while (p + 8 <= total) {
		s->io.seek(p, SEEK_SET, s->dato);
		if (s->io.read(c, 8, s->dato) != 8)
			break;
		uint32_t largo = u32(c + 4);
		if (!memcmp(c, "fmt ", 4) && largo >= 16) {
			memset(f, 0, sizeof(f));
			s->io.read(f, largo < sizeof(f) ? largo : sizeof(f), s->dato);
			formato = f[0] | f[1] << 8;
			if (formato == 0xFFFE)
				formato = f[24] | f[25] << 8;
			s->canales = f[2] | f[3] << 8;
			info->samplerate = u32(f + 4);
			s->bits = f[14] | f[15] << 8;
		} else if (!memcmp(c, "data", 4)) {
			if ((formato != 1 && formato != 3) || !s->canales || s->bits < 8 || s->bits > 32
					|| s->bits % 8 || (formato == 3 && s->bits != 32))
				return 0;
			if (largo > total - p - 8)
				largo = (uint32_t)(total - p - 8);
			s->flotante = formato == 3;
			s->bloque = s->canales * s->bits / 8;
			s->inicio = p + 8;
			s->cuadros = largo / s->bloque;
			s->io.seek(s->inicio, SEEK_SET, s->dato);
			return 1;
		}
		p += 8 + (sf_count_t)largo + (largo & 1);
	}
	return 0;
}

SNDFILE *sf_open_virtual(SF_VIRTUAL_IO *io, int modo, SF_INFO *info, void *dato)
{
	(void)modo;
	SNDFILE *s = calloc(1, sizeof(*s));
	uint8_t c[12] = { 0 };
	s->io = *io;
	s->dato = dato;
	s->io.seek(0, SEEK_SET, dato);
	s->io.read(c, 12, dato);
	s->io.seek(0, SEEK_SET, dato);
	if (!memcmp(c, "OggS", 4)) {
		ov_callbacks cb = { v_leer, v_ir, NULL, v_donde };
		if (ov_open_callbacks(s, &s->vf, NULL, 0, cb))
			goto mal;
		s->ogg = 1;
		vorbis_info *vi = ov_info(&s->vf, -1);
		s->canales = vi->channels;
		info->samplerate = vi->rate;
		s->cuadros = ov_pcm_total(&s->vf, -1);
	} else if (memcmp(c, "RIFF", 4) || memcmp(c + 8, "WAVE", 4) || !abrir_wav(s, info)) {
		goto mal;
	}
	info->channels = s->canales;
	info->frames = s->cuadros;
	info->seekable = 1;
	info->sections = 1;
	return s;
mal:
	free(s);
	return NULL;
}

SNDFILE *sf_open(const char *ruta, int modo, SF_INFO *info)
{
	static SF_VIRTUAL_IO io = { f_largo, f_ir, f_leer, NULL, f_donde };
	FILE *f = fopen(ruta, "rb");
	if (!f)
		return NULL;
	SNDFILE *s = sf_open_virtual(&io, modo, info, f);
	if (s)
		s->f = f;
	else
		fclose(f);
	return s;
}

sf_count_t sf_seek(SNDFILE *s, sf_count_t c, int desde)
{
	if (desde == SEEK_CUR)
		c += s->pos;
	else if (desde == SEEK_END)
		c += s->cuadros;
	if (c < 0 || c > s->cuadros)
		return -1;
	if (s->ogg) {
		if (ov_pcm_seek(&s->vf, c))
			return -1;
	} else {
		s->io.seek(s->inicio + c * s->bloque, SEEK_SET, s->dato);
	}
	return s->pos = c;
}

sf_count_t sf_readf_float(SNDFILE *s, float *fuera, sf_count_t cuadros)
{
	sf_count_t hechos = 0;
	if (cuadros > s->cuadros - s->pos)
		cuadros = s->cuadros - s->pos;
	while (hechos < cuadros) {
		if (s->ogg) {
			float **pcm;
			int seccion;
			long n = ov_read_float(&s->vf, &pcm, (int)(cuadros - hechos), &seccion);
			if (n == OV_HOLE)
				continue;
			if (n <= 0)
				break;
			for (long i = 0; i < n; i++)
				for (int c = 0; c < s->canales; c++)
					*fuera++ = pcm[c][i];
			hechos += n;
		} else {
			uint8_t b[4096];
			sf_count_t n = sizeof(b) / s->bloque;
			if (n > cuadros - hechos)
				n = cuadros - hechos;
			n = s->io.read(b, n * s->bloque, s->dato) / s->bloque;
			if (n <= 0)
				break;
			int t = s->bits / 8;
			for (sf_count_t i = 0; i < n * s->canales; i++) {
				const uint8_t *p = b + i * t;
				if (s->flotante) {
					memcpy(fuera++, p, 4);
				} else if (t == 1) {
					*fuera++ = (p[0] - 128) / 128.f;
				} else {
					uint32_t v = 0;
					for (int k = 0; k < t; k++)
						v |= (uint32_t)p[k] << (8 * (4 - t + k));
					*fuera++ = (int32_t)v / 2147483648.f;
				}
			}
			hechos += n;
		}
	}
	s->pos += hechos;
	return hechos;
}

int sf_error(SNDFILE *s) { return s ? SF_ERR_NO_ERROR : SF_ERR_UNRECOGNISED_FORMAT; }
const char *sf_strerror(SNDFILE *s) { return s ? "sin error" : "formato de sonido no reconocido"; }

int sf_close(SNDFILE *s)
{
	if (s->ogg)
		ov_clear(&s->vf);
	if (s->f)
		fclose(s->f);
	free(s);
	return 0;
}
