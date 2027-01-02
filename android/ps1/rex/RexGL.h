// REX: lo justo de OpenGL para la luz del motor de PS1, que no usa la gráfica para nada más. Las funciones las entrega REX
// (retro_rex_luz), así el motor no se une a ninguna biblioteca de gráfica. Firmado: CAZU
#pragma once
#include <cstdint>
#include <cstddef>
typedef unsigned GLuint, GLenum, GLbitfield; typedef int GLint, GLsizei; typedef float GLfloat; typedef unsigned char GLboolean; typedef char GLchar;
enum : GLenum {
	GL_FALSE = 0, GL_TRUE = 1, GL_TRIANGLES = 4, GL_DEPTH_BUFFER_BIT = 0x100, GL_ALWAYS = 0x207, GL_COLOR_BUFFER_BIT = 0x4000, GL_CULL_FACE = 0xB44, GL_DEPTH_TEST = 0xB71,
	GL_BLEND = 0xBE2, GL_SCISSOR_TEST = 0xC11, GL_UNPACK_ALIGNMENT = 0xCF5, GL_TEXTURE_2D = 0xDE1, GL_SHORT = 0x1402, GL_UNSIGNED_BYTE = 0x1401, GL_UNSIGNED_SHORT = 0x1403, GL_UNSIGNED_INT = 0x1405, GL_FLOAT = 0x1406,
	GL_DEPTH_COMPONENT = 0x1902, GL_RGBA = 0x1908, GL_NEAREST = 0x2600, GL_LINEAR = 0x2601, GL_TEXTURE_MAG_FILTER = 0x2800, GL_TEXTURE_MIN_FILTER = 0x2801, GL_TEXTURE_WRAP_S = 0x2802,
	GL_TEXTURE_WRAP_T = 0x2803, GL_RGBA8 = 0x8058, GL_CLAMP_TO_EDGE = 0x812F, GL_R16UI = 0x8234, GL_TEXTURE0 = 0x84C0, GL_RGBA32F = 0x8814, GL_ARRAY_BUFFER = 0x8892, GL_STREAM_DRAW = 0x88E0,
	GL_FRAGMENT_SHADER = 0x8B30, GL_VERTEX_SHADER = 0x8B31, GL_LINK_STATUS = 0x8B82, GL_READ_FRAMEBUFFER = 0x8CA8, GL_DRAW_FRAMEBUFFER = 0x8CA9, GL_DEPTH_COMPONENT32F = 0x8CAC,
	GL_COLOR_ATTACHMENT0 = 0x8CE0, GL_DEPTH_ATTACHMENT = 0x8D00, GL_FRAMEBUFFER = 0x8D40, GL_RED_INTEGER = 0x8D94, GL_PIXEL_UNPACK_BUFFER = 0x88EC,
};
#define REX_GL(F) \
	F(void, glActiveTexture, (GLenum)) F(void, glAttachShader, (GLuint, GLuint)) F(void, glBindBuffer, (GLenum, GLuint)) F(void, glBindFramebuffer, (GLenum, GLuint)) \
	F(void, glBindTexture, (GLenum, GLuint)) F(void, glBindVertexArray, (GLuint)) F(void, glBlitFramebuffer, (GLint, GLint, GLint, GLint, GLint, GLint, GLint, GLint, GLbitfield, GLenum)) \
	F(void, glBufferData, (GLenum, ptrdiff_t, const void*, GLenum)) F(void, glClear, (GLbitfield)) F(void, glColorMask, (GLboolean, GLboolean, GLboolean, GLboolean)) F(void, glCompileShader, (GLuint)) \
	F(GLuint, glCreateProgram, ()) F(GLuint, glCreateShader, (GLenum)) F(void, glDeleteBuffers, (GLsizei, const GLuint*)) F(void, glDeleteFramebuffers, (GLsizei, const GLuint*)) \
	F(void, glDeleteProgram, (GLuint)) F(void, glDeleteShader, (GLuint)) F(void, glDeleteTextures, (GLsizei, const GLuint*)) F(void, glDeleteVertexArrays, (GLsizei, const GLuint*)) \
	F(void, glDepthFunc, (GLenum)) F(void, glDepthMask, (GLboolean)) F(void, glDisable, (GLenum)) F(void, glDrawArrays, (GLenum, GLint, GLsizei)) F(void, glEnable, (GLenum)) \
	F(void, glEnableVertexAttribArray, (GLuint)) F(void, glFramebufferTexture2D, (GLenum, GLenum, GLenum, GLuint, GLint)) F(void, glGenBuffers, (GLsizei, GLuint*)) \
	F(void, glGenFramebuffers, (GLsizei, GLuint*)) F(void, glGenTextures, (GLsizei, GLuint*)) F(void, glGenVertexArrays, (GLsizei, GLuint*)) \
	F(void, glGetProgramInfoLog, (GLuint, GLsizei, GLsizei*, GLchar*)) F(void, glGetProgramiv, (GLuint, GLenum, GLint*)) F(GLint, glGetUniformLocation, (GLuint, const GLchar*)) \
	F(void, glLinkProgram, (GLuint)) F(void, glPixelStorei, (GLenum, GLint)) F(void, glScissor, (GLint, GLint, GLsizei, GLsizei)) F(void, glShaderSource, (GLuint, GLsizei, const GLchar* const*, const GLint*)) \
	F(void, glTexImage2D, (GLenum, GLint, GLint, GLsizei, GLsizei, GLint, GLenum, GLenum, const void*)) F(void, glTexParameteri, (GLenum, GLenum, GLint)) \
	F(void, glTexSubImage2D, (GLenum, GLint, GLint, GLint, GLsizei, GLsizei, GLenum, GLenum, const void*)) F(void, glUniform1i, (GLint, GLint)) F(void, glUniform4fv, (GLint, GLsizei, const GLfloat*)) \
	F(void, glUseProgram, (GLuint)) F(void, glVertexAttribIPointer, (GLuint, GLint, GLenum, GLsizei, const void*)) F(void, glVertexAttribPointer, (GLuint, GLint, GLenum, GLboolean, GLsizei, const void*)) \
	F(void, glViewport, (GLint, GLint, GLsizei, GLsizei))
#define REX_GL_ES(r, n, a) static r (*n) a;
REX_GL(REX_GL_ES)
static bool rexTraerGL(void* (*trae)(const char*))
{
	bool bien = true;
#define REX_GL_TRAE(r, n, a) bien = ((n = (r (*) a)trae(#n)) != nullptr) && bien;
	REX_GL(REX_GL_TRAE)
	return bien;
}
