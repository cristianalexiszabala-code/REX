/* Lo justo de libsndfile para xsystem4: WAV (PCM y flotante) y Ogg Vorbis. Autor: CAZU */
#ifndef REX_SNDFILE_H
#define REX_SNDFILE_H
#include <stdint.h>
typedef int64_t sf_count_t;
typedef struct rex_sonido SNDFILE;
typedef struct { sf_count_t frames; int samplerate, channels, format, sections, seekable; } SF_INFO;
typedef struct {
	sf_count_t (*get_filelen)(void *);
	sf_count_t (*seek)(sf_count_t, int, void *);
	sf_count_t (*read)(void *, sf_count_t, void *);
	sf_count_t (*write)(const void *, sf_count_t, void *);
	sf_count_t (*tell)(void *);
} SF_VIRTUAL_IO;
enum { SF_ERR_NO_ERROR = 0, SF_ERR_UNRECOGNISED_FORMAT = 1, SFM_READ = 0x10 };
SNDFILE *sf_open(const char *ruta, int modo, SF_INFO *info);
SNDFILE *sf_open_virtual(SF_VIRTUAL_IO *io, int modo, SF_INFO *info, void *dato);
sf_count_t sf_seek(SNDFILE *s, sf_count_t cuadro, int desde);
sf_count_t sf_readf_float(SNDFILE *s, float *fuera, sf_count_t cuadros);
int sf_error(SNDFILE *s);
const char *sf_strerror(SNDFILE *s);
int sf_close(SNDFILE *s);
#endif
