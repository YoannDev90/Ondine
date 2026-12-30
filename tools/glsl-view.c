/*
 * glsl-view: render an Ondine fragment shader to a PPM, with no Qt.
 *
 *   glsl-view field.frag out.ppm [width height] [time] [chan0 … chan5]
 *
 * The shader Ondine emits is a Qt ShaderEffect fragment: a std140 block named
 * buf, with qt_Matrix, qt_Opacity, u_res, u_time and six channel floats. This
 * fills that block, draws one fullscreen triangle and reads the pixels back.
 * OSMesa runs it on the CPU, so it works in a container with no GPU and no qsb.
 *
 * Build: cc -O2 -o glsl-view tools/glsl-view.c -lOSMesa
 */
#include <GL/osmesa.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* OSMesa exports the shader entry points, but the GL header it ships stops at
 * version 1.2, so declare the handful this uses. */
extern GLuint glCreateShader(GLenum kind);
extern void glShaderSource(GLuint shader, GLsizei count, const char *const *strings,
                           const GLint *lengths);
extern void glCompileShader(GLuint shader);
extern void glGetShaderiv(GLuint shader, GLenum pname, GLint *value);
extern void glGetShaderInfoLog(GLuint shader, GLsizei size, GLsizei *length, char *log);
extern GLuint glCreateProgram(void);
extern void glAttachShader(GLuint program, GLuint shader);
extern void glLinkProgram(GLuint program);
extern void glGetProgramiv(GLuint program, GLenum pname, GLint *value);
extern void glGetProgramInfoLog(GLuint program, GLsizei size, GLsizei *length, char *log);
extern void glUseProgram(GLuint program);
extern void glGenBuffers(GLsizei count, GLuint *buffers);
extern void glBindBuffer(GLenum target, GLuint buffer);
extern void glBufferData(GLenum target, GLsizeiptr size, const void *data, GLenum usage);
extern void glBindBufferBase(GLenum target, GLuint index, GLuint buffer);
extern void glGenVertexArrays(GLsizei count, GLuint *arrays);
extern void glBindVertexArray(GLuint array);

static const char *VERTEX = "#version 440\n"
                            "void main() {\n"
                            "    vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);\n"
                            "    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);\n"
                            "}\n";

/* Mirrors the std140 block Ondine emits. A vec2 is aligned on 8 bytes, so
 * u_res sits at 72, not at the 68 a packed C struct would give it. */
struct buf {
    float matrix[16]; /*   0 */
    float opacity;    /*  64 */
    float pad;        /*  68 */
    float res[2];     /*  72 */
    float time;       /*  80 */
    float chan[6];    /*  84 */
};

static char *slurp(const char *path) {
    FILE *file = fopen(path, "rb");
    if (!file) {
        perror(path);
        return NULL;
    }
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    fseek(file, 0, SEEK_SET);
    char *text = malloc((size_t)size + 1);
    if (!text || fread(text, 1, (size_t)size, file) != (size_t)size) {
        perror(path);
        fclose(file);
        free(text);
        return NULL;
    }
    text[size] = '\0';
    fclose(file);
    return text;
}

static GLuint compile(GLenum kind, const char *source) {
    GLuint shader = glCreateShader(kind);
    glShaderSource(shader, 1, &source, NULL);
    glCompileShader(shader);
    GLint ok = 0;
    glGetShaderiv(shader, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        char log[8192];
        glGetShaderInfoLog(shader, sizeof log, NULL, log);
        fprintf(stderr, "%s shader failed:\n%s\n",
                kind == GL_VERTEX_SHADER ? "vertex" : "fragment", log);
        exit(1);
    }
    return shader;
}

int main(int argc, char **argv) {
    if (argc < 3) {
        fprintf(stderr,
                "usage: glsl-view field.frag out.ppm [width height] [time] [chan0 … chan5]\n");
        return 2;
    }
    char *source = slurp(argv[1]);
    if (!source) {
        return 1;
    }
    int width = argc > 3 ? atoi(argv[3]) : 1280;
    int height = argc > 4 ? atoi(argv[4]) : 720;
    float time = argc > 5 ? (float)atof(argv[5]) : 0.0f;

    OSMesaContext ctx = OSMesaCreateContextAttribs(
        (const int[]){OSMESA_FORMAT,   OSMESA_RGBA,
                      OSMESA_PROFILE,  OSMESA_CORE_PROFILE,
                      OSMESA_CONTEXT_MAJOR_VERSION, 4,
                      OSMESA_CONTEXT_MINOR_VERSION, 5,
                      0},
        NULL);
    if (!ctx) {
        fprintf(stderr, "no OSMesa context\n");
        return 1;
    }
    unsigned char *pixels = malloc((size_t)width * height * 4);
    if (!OSMesaMakeCurrent(ctx, pixels, GL_UNSIGNED_BYTE, width, height)) {
        fprintf(stderr, "no OSMesa buffer\n");
        return 1;
    }
    const char *renderer = (const char *)glGetString(GL_RENDERER);
    if (renderer) {
        fprintf(stderr, "renderer: %s\n", renderer);
    }

    GLuint program = glCreateProgram();
    glAttachShader(program, compile(GL_VERTEX_SHADER, VERTEX));
    glAttachShader(program, compile(GL_FRAGMENT_SHADER, source));
    glLinkProgram(program);
    GLint ok = 0;
    glGetProgramiv(program, GL_LINK_STATUS, &ok);
    if (!ok) {
        char log[8192];
        glGetProgramInfoLog(program, sizeof log, NULL, log);
        fprintf(stderr, "link failed:\n%s\n", log);
        return 1;
    }
    glUseProgram(program);

    struct buf block;
    memset(&block, 0, sizeof block);
    for (int i = 0; i < 4; ++i) {
        block.matrix[i * 5] = 1.0f;
    }
    block.opacity = 1.0f;
    block.res[0] = (float)width;
    block.res[1] = (float)height;
    block.time = time;
    for (int i = 0; i < 6 && 6 + i < argc; ++i) {
        block.chan[i] = (float)atof(argv[6 + i]);
    }

    GLuint ubo = 0;
    glGenBuffers(1, &ubo);
    glBindBuffer(GL_UNIFORM_BUFFER, ubo);
    glBufferData(GL_UNIFORM_BUFFER, sizeof block, &block, GL_DYNAMIC_DRAW);
    glBindBufferBase(GL_UNIFORM_BUFFER, 0, ubo);

    /* A core profile will not draw without a vertex array bound, even though
     * the vertex shader takes no attributes. */
    GLuint vao = 0;
    glGenVertexArrays(1, &vao);
    glBindVertexArray(vao);

    glViewport(0, 0, width, height);
    glClearColor(0.0f, 0.0f, 0.0f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);
    glDrawArrays(GL_TRIANGLES, 0, 3);
    glFinish();

    unsigned char *readback = malloc((size_t)width * height * 4);
    glReadPixels(0, 0, width, height, GL_RGBA, GL_UNSIGNED_BYTE, readback);

    FILE *out = fopen(argv[2], "wb");
    if (!out) {
        perror(argv[2]);
        return 1;
    }
    fprintf(out, "P6\n%d %d\n255\n", width, height);
    /* glReadPixels hands back the bottom row first. */
    for (int y = height - 1; y >= 0; --y) {
        for (int x = 0; x < width; ++x) {
            fwrite(&readback[(y * width + x) * 4], 1, 3, out);
        }
    }
    fclose(out);

    OSMesaDestroyContext(ctx);
    free(pixels);
    free(readback);
    free(source);
    return 0;
}
