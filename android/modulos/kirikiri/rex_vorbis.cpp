// REX: música y voces .ogg (Vorbis) para Kirikiri SDL2 en el navegador.
// En el PC eso lo hace wuvorbis.dll, que aquí no existe; se usa libvorbisfile (BSD, puerto de Emscripten).
// Firmado: CAZU
#include "tjsCommHead.h"
#include "StorageIntf.h"
#include "WaveIntf.h"
#include <memory>
#include <vorbis/vorbisfile.h>

class REXVorbis : public tTVPWaveDecoder
{
	std::unique_ptr<tTJSBinaryStream> flujo;
	OggVorbis_File ov;
	bool abierto = false;
	tTVPWaveFormat formato;

	static size_t leer(void *a, size_t t, size_t n, void *yo)
	{
		return t ? ((REXVorbis *)yo)->flujo->Read(a, (tjs_uint)(t * n)) / t : 0;
	}
	static int saltar(void *yo, ogg_int64_t d, int desde)
	{
		((REXVorbis *)yo)->flujo->Seek(d, desde == SEEK_SET ? TJS_BS_SEEK_SET : desde == SEEK_CUR ? TJS_BS_SEEK_CUR : TJS_BS_SEEK_END);
		return 0;
	}
	static long donde(void *yo) { return (long)((REXVorbis *)yo)->flujo->GetPosition(); }

public:
	explicit REXVorbis(tTJSBinaryStream *s) : flujo(s) {}
	~REXVorbis() override { if(abierto) ov_clear(&ov); }

	bool Abrir()
	{
		ov_callbacks c = { leer, saltar, nullptr, donde };
		if(ov_open_callbacks(this, &ov, nullptr, 0, c) != 0) return false;
		abierto = true;
		vorbis_info *i = ov_info(&ov, -1);
		if(!i) return false;
		memset(&formato, 0, sizeof(formato));
		formato.SamplesPerSec = i->rate;
		formato.Channels = i->channels;
		formato.BitsPerSample = 16;
		formato.BytesPerSample = 2;
		formato.Seekable = true;
		ogg_int64_t total = ov_pcm_total(&ov, -1);
		formato.TotalSamples = total > 0 ? total : 0;
		formato.TotalTime = formato.TotalSamples * 1000 / i->rate;
		return true;
	}
	void GetFormat(tTVPWaveFormat &f) override { f = formato; }
	bool Render(void *buf, tjs_uint pedidas, tjs_uint &dadas) override
	{
		const int marco = formato.Channels * 2;
		int falta = pedidas * marco, pos = 0, parte;
		while(falta > 0)
		{
			long r = ov_read(&ov, (char *)buf + pos, falta, 0, 2, 1, &parte);
			if(r == OV_HOLE) continue;
			if(r <= 0) break;
			pos += r;
			falta -= r;
		}
		dadas = pos / marco;
		return dadas >= pedidas;
	}
	bool SetPosition(tjs_uint64 m) override { return ov_pcm_seek(&ov, m) == 0; }
};

class REXVorbisCreador : public tTVPWaveDecoderCreator
{
public:
	tTVPWaveDecoder *Create(const ttstr &nombre, const ttstr &ext) override
	{
		if(ext != TJS_W(".ogg")) return nullptr;
		try
		{
			std::unique_ptr<REXVorbis> d(new REXVorbis(TVPCreateStream(nombre)));
			return d->Abrir() ? d.release() : nullptr;
		}
		catch(...) { return nullptr; }
	}
};
static REXVorbisCreador creador;
void REXRegistrarVorbis() { TVPRegisterWaveDecoderCreator(&creador); }
