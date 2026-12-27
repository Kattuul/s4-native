/* Synthetic SDL renderer probe for Terra Renovata AP 3.6 (source committed; builds, logs and
 * dumps stay outside the repo, see README.md).
 *
 * Runs on the real display session (reference system: Wayland/GNOME, Vega 56/amdgpu). Creates
 * small real windows; the vulkan and gpu renderers need a real surface. No game code, no game
 * files, no registry access. Every run is one process, bounded by the caller (run.sh uses
 * `timeout`); the probe itself terminates after its frame count.
 *
 * What the readback modes prove and what they do NOT prove: SDL_RenderReadPixels reads the
 * renderer's current target (offscreen texture or window back buffer). That is not the same as
 * the physical monitor pixels a camera would see; statements about "identical output" always
 * mean identical readback, never physical monitor pixels.
 *
 * Modes:
 *   modes
 *       Every display SDL sees with all its modes (resolution @ refresh rate): the monitor-rate
 *       inventory for measurement conditions. No renderer, no window; reads only.
 *   info <driver>
 *       Active renderer name check, SDL/version/video driver, texture format list, native
 *       ABGR8888/XBGR8888 flags, max texture size, output size, VSync readback, display mode,
 *       SDL_GPU device info for the gpu driver.
 *   format <driver> <abgr8888|xbgr8888|auto> <game|layout|alphagrid> [W H]
 *       Upload/readback format proof with synthetic byte-wise RGBA frames. `auto` mirrors
 *       renderer.rs select_frame_format (AP 3.5): ABGR8888 when the renderer lists it natively,
 *       else the contractual fallback XBGR8888; the choice and its native flag are printed.
 *       Patterns: game (alpha 255, the guest contract), layout (alpha 0/64/128/255 checkerboard,
 *       blend mode forced to NONE to isolate the memory layout), alphagrid (alpha gradient over
 *       an odd width). Default size 7x5; odd widths like 13x11 or 21x9 are supported.
 *       Expected: colours exact on every backend; ABGR8888 keeps the alpha byte exactly,
 *       XBGR8888 ignores the fourth byte (X). Software converts mask-based and stays colour-exact.
 *   scale <driver> <nearest|linear|pixelart|integer> <srcW> <srcH> <outW> <outH> <outfile> [infile.raw]
 *       Scaling readback: deterministic feature pattern, ABGR8888 streaming texture, target
 *       texture outW x outH, logical presentation letterbox (integer-scale for `integer`).
 *       Prints the letterbox geometry (logical presentation + viewport), disables the logical
 *       presentation for the readback so the full target including letterbox bars is read (the
 *       rendered content is unaffected), checks nearest at an exact integer factor against
 *       absolutely expected source blocks, and writes the raw RGBA readback to <outfile>.
 *       With the optional [infile.raw] (AP 4K-05), the source is read from that raw RGBA file
 *       (srcW*srcH*4 bytes) instead of the built-in pattern, so the SDL scaling can be compared
 *       with other upscalers (e.g. tools/fsr1probe) on the identical input; without it the
 *       behaviour is unchanged.
 *   resize <driver> <outfile-prefix>
 *       Resize behaviour: renders the feature pattern, then requests several window sizes
 *       (including odd ones) via SDL_SetWindowSize, pumps events, and dumps a readback per step.
 *       Prints the window pixel size and render output size SDL actually reports after each
 *       step. On Wayland a size request goes to the compositor; whether it takes effect is
 *       printed as observed, not assumed.
 *   bench <driver> <vsync 0|1> <warmup> <frames> <srcW> <srcH> <winW> <winH> <csvfile>
 *       Runtime measurement with identical content and identical frame format: a real window
 *       winW x winH, a streaming texture srcW x srcH in the auto-selected upload format (as
 *       `format auto`), logical presentation srcW x srcH letterbox, one scale mode (pixelart,
 *       the game default). Every frame uploads the SAME buffer (SDL_UpdateTexture), clears,
 *       renders the texture and presents. `warmup` frames run unrecorded; then `frames` frames
 *       are timed per phase (update / clear+render / present / total) into a CSV:
 *       frame,update_ms,render_ms,present_ms,total_ms,rss_kb (rss_kb: resident set size in kB
 *       from /proc/self/status, -1 off Linux; AP 4K-01). VSync is set with SDL_SetRenderVSync and
 *       the read-back state is printed. VSync 0 gives raw backend times, VSync 1 gives pacing
 *       (present waits for the display); the two must not be mixed in one comparison.
 *
 * Exit code 0 = all checks passed, 1 = failure, 2 = usage/setup error.
 * Diagnostic output is English only (debug output, cf. AGENTS.md).
 */
#include <SDL3/SDL.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static int failures = 0;

#define CHECK(cond, ...) do { if (!(cond)) { printf("FAIL: "); printf(__VA_ARGS__); printf(" [sdl: %s]\n", SDL_GetError()); failures++; } } while (0)

static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
}

/* Resident set size in kB from /proc/self/status (Linux); -1 when unavailable. */
static long rss_kb(void) {
#ifdef __linux__
    FILE *f = fopen("/proc/self/status", "r");
    if (!f) return -1;
    char line[256];
    long v = -1;
    while (fgets(line, sizeof(line), f)) {
        if (strncmp(line, "VmRSS:", 6) == 0) { sscanf(line + 6, "%ld", &v); break; }
    }
    fclose(f);
    return v;
#else
    return -1;
#endif
}

static SDL_Window *make_window(int w, int h) {
    if (!SDL_Init(SDL_INIT_VIDEO)) { printf("FAIL: SDL_Init: %s\n", SDL_GetError()); exit(2); }
    SDL_Window *win = SDL_CreateWindow("s4-renderer-probe", w, h, SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY);
    if (!win) { printf("FAIL: SDL_CreateWindow: %s\n", SDL_GetError()); exit(2); }
    return win;
}

static SDL_Renderer *make_renderer(SDL_Window *w, const char *driver) {
    SDL_Renderer *r = SDL_CreateRenderer(w, driver);
    if (!r) { printf("FAIL: SDL_CreateRenderer(%s): %s\n", driver, SDL_GetError()); exit(2); }
    const char *active = SDL_GetRendererName(r);
    printf("active renderer: %s (requested %s)\n", active ? active : "?", driver);
    if (!active || SDL_strcasecmp(active, driver) != 0) {
        printf("FAIL: active renderer %s does not match request %s\n", active ? active : "?", driver);
        exit(2);
    }
    return r;
}

/* Read back the whole current render target as byte-wise RGBA (RGBA32 alias). */
static bool readback_rgba32(SDL_Renderer *r, int w, int h, unsigned char *out) {
    SDL_Surface *s = SDL_RenderReadPixels(r, NULL);
    if (!s) { printf("FAIL: SDL_RenderReadPixels: %s\n", SDL_GetError()); return false; }
    SDL_Surface *c = SDL_ConvertSurface(s, SDL_PIXELFORMAT_RGBA32);
    SDL_DestroySurface(s);
    if (!c) { printf("FAIL: SDL_ConvertSurface: %s\n", SDL_GetError()); return false; }
    if (c->w != w || c->h != h) {
        printf("FAIL: readback size %dx%d, expected %dx%d\n", c->w, c->h, w, h);
        SDL_DestroySurface(c);
        return false;
    }
    for (int y = 0; y < h; y++)
        memcpy(out + (size_t)y * w * 4, (unsigned char *)c->pixels + (size_t)y * c->pitch, (size_t)w * 4);
    SDL_DestroySurface(c);
    return true;
}

/* The renderer's native texture format list (SDL.renderer.texture_formats). */
static int format_list(SDL_Renderer *r, SDL_PixelFormat *out, int max) {
    SDL_PropertiesID props = SDL_GetRendererProperties(r);
    const SDL_PixelFormat *list = SDL_GetPointerProperty(props, "SDL.renderer.texture_formats", NULL);
    int n = 0;
    if (list) {
        for (int i = 0; i < max && list[i] != SDL_PIXELFORMAT_UNKNOWN; i++) out[n++] = list[i];
    }
    return n;
}

static bool format_native(SDL_Renderer *r, SDL_PixelFormat f) {
    SDL_PixelFormat list[64];
    int n = format_list(r, list, 64);
    for (int i = 0; i < n; i++) if (list[i] == f) return true;
    return false;
}

/* Mirrors renderer.rs select_frame_format (AP 3.5): the preferred format (ABGR8888 on
 * little-endian) when the renderer lists it natively, else the contractual fallback XBGR8888. */
static SDL_PixelFormat select_frame_format(SDL_Renderer *r, bool *native) {
    if (format_native(r, SDL_PIXELFORMAT_ABGR8888)) { *native = true; return SDL_PIXELFORMAT_ABGR8888; }
    *native = format_native(r, SDL_PIXELFORMAT_XBGR8888);
    return SDL_PIXELFORMAT_XBGR8888;
}

static void print_gpu_info(SDL_Renderer *r) {
    SDL_PropertiesID props = SDL_GetRendererProperties(r);
    SDL_GPUDevice *dev = SDL_GetPointerProperty(props, "SDL.renderer.gpu.device", NULL);
    if (!dev) { printf("gpu device property: (none)\n"); return; }
    const char *drv = SDL_GetGPUDeviceDriver(dev);
    printf("gpu device driver (SDL_GetGPUDeviceDriver): %s\n", drv ? drv : "(null)");
    SDL_PropertiesID dp = SDL_GetGPUDeviceProperties(dev);
    if (!dp) { printf("gpu device properties: unavailable: %s\n", SDL_GetError()); return; }
    const char *name = SDL_GetStringProperty(dp, "SDL.gpu.device.name", NULL);
    const char *dname = SDL_GetStringProperty(dp, "SDL.gpu.device.driver_name", NULL);
    const char *dver = SDL_GetStringProperty(dp, "SDL.gpu.device.driver_version", NULL);
    const char *dinfo = SDL_GetStringProperty(dp, "SDL.gpu.device.driver_info", NULL);
    printf("gpu device name: %s\n", name ? name : "(unset)");
    printf("gpu driver name: %s\n", dname ? dname : "(unset)");
    printf("gpu driver version: %s\n", dver ? dver : "(unset)");
    printf("gpu driver info: %s\n", dinfo ? dinfo : "(unset)");
}

static void print_env(void) {
    int v = SDL_GetVersion();
    printf("sdl version: %d.%d.%d (runtime), headers %d.%d.%d, video driver: %s\n",
           SDL_VERSIONNUM_MAJOR(v), SDL_VERSIONNUM_MINOR(v), SDL_VERSIONNUM_MICRO(v),
           SDL_MAJOR_VERSION, SDL_MINOR_VERSION, SDL_MICRO_VERSION,
           SDL_GetCurrentVideoDriver() ? SDL_GetCurrentVideoDriver() : "?");
    SDL_DisplayID d = SDL_GetPrimaryDisplay();
    const SDL_DisplayMode *m = d ? SDL_GetCurrentDisplayMode(d) : NULL;
    if (m) printf("primary display mode: %dx%d@%.2f Hz\n", m->w, m->h, m->refresh_rate);
    const char *name = d ? SDL_GetDisplayName(d) : NULL;
    printf("primary display: %s\n", name ? name : "?");
}

/* Every display SDL sees with all its modes (resolution @ Hz): the monitor-rate inventory for
 * measurement conditions. No renderer, no window; reads only. */
static int mode_modes(void) {
    if (!SDL_Init(SDL_INIT_VIDEO)) { printf("FAIL: SDL_Init: %s\n", SDL_GetError()); return 2; }
    print_env();
    int n = 0;
    SDL_DisplayID *ids = SDL_GetDisplays(&n);
    if (!ids) { printf("FAIL: SDL_GetDisplays: %s\n", SDL_GetError()); SDL_Quit(); return 2; }
    SDL_DisplayID primary = SDL_GetPrimaryDisplay();
    for (int i = 0; i < n; i++) {
        SDL_DisplayID d = ids[i];
        const char *name = SDL_GetDisplayName(d);
        printf("display %d: %s (primary: %d)\n", i, name ? name : "?", d == primary);
        const SDL_DisplayMode *cur = SDL_GetCurrentDisplayMode(d);
        if (cur) printf("  current mode: %dx%d@%.2f Hz\n", cur->w, cur->h, cur->refresh_rate);
        int count = 0;
        SDL_DisplayMode **modes = SDL_GetFullscreenDisplayModes(d, &count);
        if (!modes) { printf("  modes: unavailable: %s\n", SDL_GetError()); continue; }
        printf("  modes (%d):\n", count);
        for (int j = 0; j < count; j++)
            printf("    %dx%d@%.2f Hz format=%s\n", modes[j]->w, modes[j]->h, modes[j]->refresh_rate,
                   SDL_GetPixelFormatName(modes[j]->format));
        SDL_free(modes);
    }
    SDL_free(ids);
    SDL_Quit();
    return failures ? 1 : 0;
}

/* ---- synthetic patterns (byte-wise RGBA, guest contract: A=255) ---- */

static void pattern_game(unsigned char *px, int w, int h) {
    for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
        unsigned char *p = px + ((size_t)y * w + x) * 4;
        p[0] = (unsigned char)((x * 40 + y * 7) % 256);
        p[1] = (unsigned char)((x * 11 + y * 40) % 256);
        p[2] = (unsigned char)((x * 23 + y * 29) % 256);
        p[3] = 255;
    }
}

static void pattern_layout(unsigned char *px, int w, int h) {
    pattern_game(px, w, h);
    for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
        unsigned char *p = px + ((size_t)y * w + x) * 4;
        p[3] = (unsigned char[]){0, 64, 128, 255}[(x + y) % 4];
    }
}

/* Alpha gradient over an odd width: every column a different alpha, rows shift it. */
static void pattern_alphagrid(unsigned char *px, int w, int h) {
    pattern_game(px, w, h);
    for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
        unsigned char *p = px + ((size_t)y * w + x) * 4;
        p[3] = (unsigned char)((x * 255 / (w > 1 ? w - 1 : 1) + y * 17) % 256);
    }
}

/* Deterministic feature pattern for scale comparisons. */
static void pattern_scale(unsigned char *px, int w, int h) {
    for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) {
        unsigned char *p = px + ((size_t)y * w + x) * 4;
        p[0] = (unsigned char)((x * 36) % 256);
        p[1] = (unsigned char)((y * 36) % 256);
        p[2] = (unsigned char)(((x * 7 + y * 13) % 8) * 36);
        p[3] = 255;
    }
    unsigned char *set = px + ((size_t)(h / 2) * w + (w / 2)) * 4;
    set[0] = 0; set[1] = 255; set[2] = 0; set[3] = 255;           /* green centre */
    /* Blue right next to it; skipped for w <= 2, where w/2+1 would write past the end of the
     * buffer (heap overflow). Same guard as the Rust port in tools/fsr1probe/src/patterns.rs,
     * so both patterns stay byte-identical for every size. */
    if (w / 2 + 1 < w) {
        unsigned char *set2 = px + ((size_t)(h / 2) * w + (w / 2 + 1)) * 4;
        set2[0] = 0; set2[1] = 0; set2[2] = 255; set2[3] = 255;
    }
    unsigned char *corner = px;
    corner[0] = 255; corner[1] = 255; corner[2] = 255; corner[3] = 255; /* white corner */
}

static unsigned long fnv1a(const unsigned char *buf, size_t n) {
    unsigned long h = 1469598103934665603UL;
    for (size_t i = 0; i < n; i++) { h ^= buf[i]; h *= 1099511628211UL; }
    return h;
}

/* ---- modes ---- */

static int mode_info(const char *driver) {
    SDL_Window *w = make_window(64, 48);
    print_env();
    SDL_Renderer *r = make_renderer(w, driver);
    SDL_PixelFormat list[64];
    int n = format_list(r, list, 64);
    printf("texture formats (%d):", n);
    for (int i = 0; i < n; i++) printf(" %s", SDL_GetPixelFormatName(list[i]));
    printf("\n");
    printf("native XBGR8888: %d\n", format_native(r, SDL_PIXELFORMAT_XBGR8888));
    printf("native ABGR8888: %d\n", format_native(r, SDL_PIXELFORMAT_ABGR8888));
    bool native = false;
    SDL_PixelFormat sel = select_frame_format(r, &native);
    printf("auto-selected upload format: %s (native: %d)\n", SDL_GetPixelFormatName(sel), native);
    SDL_PropertiesID props = SDL_GetRendererProperties(r);
    printf("max texture size: %lld\n", (long long)SDL_GetNumberProperty(props, "SDL.renderer.max_texture_size", -1));
    int ow = 0, oh = 0;
    SDL_GetRenderOutputSize(r, &ow, &oh);
    printf("output size: %dx%d\n", ow, oh);
    int vsync = 0;
    SDL_GetRenderVSync(r, &vsync);
    printf("vsync readback: %d\n", vsync);
    if (SDL_strcasecmp(driver, "gpu") == 0) print_gpu_info(r);
    SDL_DestroyRenderer(r);
    SDL_DestroyWindow(w);
    SDL_Quit();
    return failures ? 1 : 0;
}

static int mode_format(const char *driver, const char *fmtname, const char *kind, int W, int H) {
    SDL_PixelFormat fmt;
    bool want_auto = strcmp(fmtname, "auto") == 0;
    if (strcmp(fmtname, "xbgr8888") == 0) fmt = SDL_PIXELFORMAT_XBGR8888;
    else if (strcmp(fmtname, "abgr8888") == 0) fmt = SDL_PIXELFORMAT_ABGR8888;
    else if (want_auto) fmt = SDL_PIXELFORMAT_UNKNOWN; /* selected after renderer creation */
    else { printf("unknown format %s\n", fmtname); return 2; }
    int pattern = 0; /* 0 game, 1 layout, 2 alphagrid */
    if (strcmp(kind, "layout") == 0) pattern = 1;
    else if (strcmp(kind, "alphagrid") == 0) pattern = 2;
    else if (strcmp(kind, "game") != 0) { printf("unknown kind %s\n", kind); return 2; }
    if (W <= 0 || H <= 0 || W > 4096 || H > 4096) { printf("bad size %dx%d\n", W, H); return 2; }

    unsigned char *src = malloc((size_t)W * H * 4);
    unsigned char *got = malloc((size_t)W * H * 4);
    if (pattern == 1) pattern_layout(src, W, H);
    else if (pattern == 2) pattern_alphagrid(src, W, H);
    else pattern_game(src, W, H);

    SDL_Window *w = make_window(64, 48);
    SDL_Renderer *r = make_renderer(w, driver);
    bool native = false;
    if (want_auto) {
        fmt = select_frame_format(r, &native);
        printf("auto-selected upload format: %s (native: %d)\n", SDL_GetPixelFormatName(fmt), native);
    } else {
        printf("format %s native: %d\n", SDL_GetPixelFormatName(fmt), format_native(r, fmt));
    }

    SDL_Texture *tex = SDL_CreateTexture(r, fmt, SDL_TEXTUREACCESS_STREAMING, W, H);
    CHECK(tex != NULL, "SDL_CreateTexture %s", SDL_GetPixelFormatName(fmt));
    if (!tex) return 1;
    if (pattern != 0) {
        /* Isolate the memory layout from alpha blending. */
        CHECK(SDL_SetTextureBlendMode(tex, SDL_BLENDMODE_NONE), "SetTextureBlendMode NONE");
    }
    CHECK(SDL_UpdateTexture(tex, NULL, src, W * 4), "SDL_UpdateTexture");

    SDL_Texture *target = SDL_CreateTexture(r, SDL_PIXELFORMAT_RGBA32, SDL_TEXTUREACCESS_TARGET, W, H);
    CHECK(target != NULL, "create target");
    if (!target) return 1;
    CHECK(SDL_SetRenderTarget(r, target), "SetRenderTarget");
    CHECK(SDL_SetRenderDrawColor(r, 0, 0, 0, 255), "SetRenderDrawColor");
    CHECK(SDL_RenderClear(r), "RenderClear");
    CHECK(SDL_RenderTexture(r, tex, NULL, NULL), "RenderTexture");
    bool ok = readback_rgba32(r, W, H, got);
    CHECK(ok, "readback");
    SDL_SetRenderTarget(r, NULL);

    int bad = 0;
    for (int i = 0; i < W * H; i++) {
        unsigned char *s = src + (size_t)i * 4, *g = got + (size_t)i * 4;
        unsigned char exp[4] = {s[0], s[1], s[2], 255};
        /* ABGR8888 keeps the alpha byte; XBGR8888's fourth byte is X (unused) -> opaque. */
        if (fmt == SDL_PIXELFORMAT_ABGR8888) exp[3] = s[3];
        if (memcmp(g, exp, 4) != 0) {
            if (bad < 8)
                printf("pixel %d: got (%d,%d,%d,%d) expected (%d,%d,%d,%d)\n", i, g[0], g[1], g[2], g[3], exp[0], exp[1], exp[2], exp[3]);
            bad++;
        }
    }
    printf("format %s kind %s size %dx%d on %s: %s (%d/%d pixels wrong)\n",
           SDL_GetPixelFormatName(fmt), kind, W, H, driver, bad ? "FAIL" : "PASS", bad, W * H);
    if (bad) failures++;

    /* Exercise the window present path once (the game presents to the window). */
    CHECK(SDL_RenderClear(r), "window RenderClear");
    CHECK(SDL_RenderTexture(r, tex, NULL, NULL), "window RenderTexture");
    CHECK(SDL_RenderPresent(r), "window RenderPresent");

    free(src); free(got);
    SDL_DestroyTexture(target);
    SDL_DestroyTexture(tex);
    SDL_DestroyRenderer(r);
    SDL_DestroyWindow(w);
    SDL_Quit();
    return failures ? 1 : 0;
}

static int mode_scale(const char *driver, const char *modename, int srcW, int srcH, int outW, int outH, const char *outfile, const char *infile) {
    SDL_ScaleMode sm;
    SDL_RendererLogicalPresentation pres = SDL_LOGICAL_PRESENTATION_LETTERBOX;
    if (strcmp(modename, "nearest") == 0) sm = SDL_SCALEMODE_NEAREST;
    else if (strcmp(modename, "linear") == 0) sm = SDL_SCALEMODE_LINEAR;
    else if (strcmp(modename, "pixelart") == 0) sm = SDL_SCALEMODE_PIXELART;
    else if (strcmp(modename, "integer") == 0) { sm = SDL_SCALEMODE_NEAREST; pres = SDL_LOGICAL_PRESENTATION_INTEGER_SCALE; }
    else { printf("unknown scale mode %s\n", modename); return 2; }
    if (srcW <= 0 || srcH <= 0 || outW <= 0 || outH <= 0 || outW > 8192 || outH > 8192) {
        printf("bad size %dx%d -> %dx%d\n", srcW, srcH, outW, outH); return 2;
    }

    unsigned char *src = malloc((size_t)srcW * srcH * 4);
    unsigned char *got = malloc((size_t)outW * outH * 4);
    if (infile) {
        /* AP 4K-05: take the source from a raw RGBA file so other upscalers can be compared on
         * the identical input. The file must hold exactly srcW*srcH*4 bytes. */
        FILE *f = fopen(infile, "rb");
        if (!f) { printf("FAIL: cannot open %s\n", infile); free(src); free(got); return 2; }
        size_t want = (size_t)srcW * srcH * 4;
        size_t gotn = fread(src, 1, want, f);
        int extra = fgetc(f);
        fclose(f);
        if (gotn != want || extra != EOF) {
            printf("FAIL: %s holds %zu bytes (+%d), expected exactly %zu\n", infile, gotn, extra == EOF ? 0 : 1, want);
            free(src); free(got); return 2;
        }
        printf("source read from %s (%zu bytes)\n", infile, want);
    } else {
        pattern_scale(src, srcW, srcH);
    }

    SDL_Window *w = make_window(64, 48);
    SDL_Renderer *r = make_renderer(w, driver);
    bool native = false;
    SDL_PixelFormat fmt = select_frame_format(r, &native);
    printf("auto-selected upload format: %s (native: %d)\n", SDL_GetPixelFormatName(fmt), native);
    SDL_Texture *tex = SDL_CreateTexture(r, fmt, SDL_TEXTUREACCESS_STREAMING, srcW, srcH);
    CHECK(tex != NULL, "create src texture");
    if (!tex) return 1;
    CHECK(SDL_SetTextureBlendMode(tex, SDL_BLENDMODE_NONE), "blend none");
    CHECK(SDL_UpdateTexture(tex, NULL, src, srcW * 4), "update src");
    bool set_ok = SDL_SetTextureScaleMode(tex, sm);
    SDL_ScaleMode readback = SDL_SCALEMODE_INVALID;
    bool get_ok = SDL_GetTextureScaleMode(tex, &readback);
    printf("scale mode set ok=%d get ok=%d readback=%d (wanted %d)\n", set_ok, get_ok, (int)readback, (int)sm);
    CHECK(set_ok && get_ok && readback == sm, "scale mode %s", modename);

    SDL_Texture *target = SDL_CreateTexture(r, SDL_PIXELFORMAT_RGBA32, SDL_TEXTUREACCESS_TARGET, outW, outH);
    CHECK(target != NULL, "create target");
    if (!target) return 1;
    CHECK(SDL_SetRenderTarget(r, target), "SetRenderTarget");
    CHECK(SDL_SetRenderLogicalPresentation(r, srcW, srcH, pres), "SetRenderLogicalPresentation");
    CHECK(SDL_SetRenderDrawColor(r, 0, 0, 0, 255), "draw color");
    CHECK(SDL_RenderClear(r), "clear");
    CHECK(SDL_RenderTexture(r, tex, NULL, NULL), "render texture");
    /* Document the letterbox geometry: logical presentation and the resulting viewport. */
    int lw = 0, lh = 0;
    SDL_RendererLogicalPresentation lmode = SDL_LOGICAL_PRESENTATION_DISABLED;
    SDL_GetRenderLogicalPresentation(r, &lw, &lh, &lmode);
    SDL_Rect vp = {0, 0, 0, 0};
    SDL_GetRenderViewport(r, &vp);
    printf("logical presentation: %dx%d mode=%d, viewport: %d,%d %dx%d (target %dx%d)\n",
           lw, lh, (int)lmode, vp.x, vp.y, vp.w, vp.h, outW, outH);
    /* Readback is clamped to the viewport; disable presentation so the full target
     * (letterbox bars included) can be read. The rendered content is unaffected. */
    CHECK(SDL_SetRenderLogicalPresentation(r, outW, outH, SDL_LOGICAL_PRESENTATION_DISABLED), "disable presentation for readback");
    bool ok = readback_rgba32(r, outW, outH, got);
    CHECK(ok, "readback");

    /* Absolute anchor: nearest at an exact integer factor with matching aspect must
     * reproduce exact source blocks. */
    /* The absolute block check only applies to the built-in pattern (a file source has no
     * absolutely expected blocks). */
    if (ok && !infile && sm == SDL_SCALEMODE_NEAREST && pres == SDL_LOGICAL_PRESENTATION_LETTERBOX
        && outW % srcW == 0 && outH % srcH == 0 && outW / srcW == outH / srcH) {
        int f = outW / srcW;
        int bad = 0;
        for (int y = 0; y < outH && bad < 8; y++) for (int x = 0; x < outW; x++) {
            unsigned char *s = src + ((size_t)(y / f) * srcW + (x / f)) * 4;
            unsigned char *g = got + ((size_t)y * outW + x) * 4;
            if (memcmp(s, g, 4) != 0) {
                printf("nearest block mismatch at (%d,%d): got (%d,%d,%d,%d) want (%d,%d,%d,%d)\n",
                       x, y, g[0], g[1], g[2], g[3], s[0], s[1], s[2], s[3]);
                bad++;
            }
        }
        printf("nearest integer-factor block check (%dx): %s\n", f, bad ? "FAIL" : "PASS");
        if (bad) failures++;
    }

    FILE *f = fopen(outfile, "wb");
    if (!f) { printf("FAIL: cannot write %s\n", outfile); failures++; }
    else { fwrite(got, 1, (size_t)outW * outH * 4, f); fclose(f); }
    printf("scale %s %s src %dx%d out %dx%d -> %s fnv=%lu\n",
           driver, modename, srcW, srcH, outW, outH, outfile, fnv1a(got, (size_t)outW * outH * 4));

    free(src); free(got);
    SDL_DestroyTexture(target);
    SDL_DestroyTexture(tex);
    SDL_DestroyRenderer(r);
    SDL_DestroyWindow(w);
    SDL_Quit();
    return failures ? 1 : 0;
}

/* Pump pending events so a resize request can take effect, then report what SDL sees now. */
static void pump_events(int rounds_ms) {
    SDL_Event ev;
    double end = now_ms() + rounds_ms;
    while (now_ms() < end) {
        while (SDL_PollEvent(&ev)) { /* drain */ }
        SDL_Delay(10);
    }
}

static int mode_resize(const char *driver, const char *prefix) {
    const int SRCW = 13, SRCH = 11; /* odd source size */
    const int sizes[][2] = {{320, 240}, {400, 300}, {257, 193}, {640, 480}, {321, 241}};
    const int n_sizes = (int)(sizeof(sizes) / sizeof(sizes[0]));
    unsigned char *src = malloc((size_t)SRCW * SRCH * 4);
    pattern_scale(src, SRCW, SRCH);

    SDL_Window *w = make_window(sizes[0][0], sizes[0][1]);
    print_env();
    SDL_Renderer *r = make_renderer(w, driver);
    bool native = false;
    SDL_PixelFormat fmt = select_frame_format(r, &native);
    printf("auto-selected upload format: %s (native: %d)\n", SDL_GetPixelFormatName(fmt), native);
    SDL_Texture *tex = SDL_CreateTexture(r, fmt, SDL_TEXTUREACCESS_STREAMING, SRCW, SRCH);
    CHECK(tex != NULL, "create src texture");
    if (!tex) return 1;
    CHECK(SDL_SetTextureBlendMode(tex, SDL_BLENDMODE_NONE), "blend none");
    CHECK(SDL_UpdateTexture(tex, NULL, src, SRCW * 4), "update src");
    CHECK(SDL_SetTextureScaleMode(tex, SDL_SCALEMODE_NEAREST), "scale nearest");

    for (int i = 0; i < n_sizes; i++) {
        if (i > 0) {
            CHECK(SDL_SetWindowSize(w, sizes[i][0], sizes[i][1]), "SetWindowSize %dx%d", sizes[i][0], sizes[i][1]);
            pump_events(400);
        }
        int ww = 0, wh = 0, ow = 0, oh = 0;
        SDL_GetWindowSizeInPixels(w, &ww, &wh);
        SDL_GetRenderOutputSize(r, &ow, &oh);
        printf("step %d: requested %dx%d, window pixels %dx%d, render output %dx%d\n",
               i, sizes[i][0], sizes[i][1], ww, wh, ow, oh);
        /* Render into a target the size of the current output and read it back. */
        SDL_Texture *target = SDL_CreateTexture(r, SDL_PIXELFORMAT_RGBA32, SDL_TEXTUREACCESS_TARGET, ow > 0 ? ow : 1, oh > 0 ? oh : 1);
        CHECK(target != NULL, "create target %dx%d", ow, oh);
        if (!target) { failures++; continue; }
        CHECK(SDL_SetRenderTarget(r, target), "SetRenderTarget");
        CHECK(SDL_SetRenderLogicalPresentation(r, SRCW, SRCH, SDL_LOGICAL_PRESENTATION_LETTERBOX), "logical presentation");
        CHECK(SDL_SetRenderDrawColor(r, 0, 0, 0, 255), "draw color");
        CHECK(SDL_RenderClear(r), "clear");
        CHECK(SDL_RenderTexture(r, tex, NULL, NULL), "render texture");
        CHECK(SDL_SetRenderLogicalPresentation(r, ow, oh, SDL_LOGICAL_PRESENTATION_DISABLED), "disable presentation for readback");
        unsigned char *got = malloc((size_t)(ow > 0 ? ow : 1) * (oh > 0 ? oh : 1) * 4);
        bool ok = readback_rgba32(r, ow, oh, got);
        CHECK(ok, "readback step %d", i);
        char path[512];
        snprintf(path, sizeof(path), "%s.%d.%dx%d.raw", prefix, i, ow, oh);
        FILE *f = fopen(path, "wb");
        if (!f) { printf("FAIL: cannot write %s\n", path); failures++; }
        else { fwrite(got, 1, (size_t)ow * oh * 4, f); fclose(f); }
        printf("step %d dump: %s fnv=%lu\n", i, path, fnv1a(got, (size_t)ow * oh * 4));
        free(got);
        SDL_SetRenderTarget(r, NULL);
        SDL_DestroyTexture(target);
        /* Also present to the window once per step (the game presents to the window). */
        CHECK(SDL_RenderClear(r), "window clear step %d", i);
        CHECK(SDL_RenderTexture(r, tex, NULL, NULL), "window render step %d", i);
        CHECK(SDL_RenderPresent(r), "window present step %d", i);
    }

    free(src);
    SDL_DestroyTexture(tex);
    SDL_DestroyRenderer(r);
    SDL_DestroyWindow(w);
    SDL_Quit();
    return failures ? 1 : 0;
}

static int mode_bench(const char *driver, int vsync, int warmup, int frames,
                      int srcW, int srcH, int winW, int winH, const char *csvfile) {
    if (vsync != 0 && vsync != 1) { printf("vsync must be 0 or 1\n"); return 2; }
    if (warmup < 0 || frames <= 0 || frames > 100000) { printf("bad warmup/frames\n"); return 2; }
    if (srcW <= 0 || srcH <= 0 || winW <= 0 || winH <= 0) { printf("bad sizes\n"); return 2; }

    unsigned char *src = malloc((size_t)srcW * srcH * 4);
    pattern_game(src, srcW, srcH); /* identical content every frame, guest contract alpha 255 */

    SDL_Window *w = make_window(winW, winH);
    print_env();
    SDL_Renderer *r = make_renderer(w, driver);
    bool native = false;
    SDL_PixelFormat fmt = select_frame_format(r, &native);
    printf("auto-selected upload format: %s (native: %d)\n", SDL_GetPixelFormatName(fmt), native);
    bool set_ok = SDL_SetRenderVSync(r, vsync);
    int readback = -1;
    SDL_GetRenderVSync(r, &readback);
    printf("vsync wanted=%d setter_ok=%d readback=%d\n", vsync, set_ok, readback);
    CHECK(set_ok && readback == vsync, "vsync %d", vsync);

    SDL_Texture *tex = SDL_CreateTexture(r, fmt, SDL_TEXTUREACCESS_STREAMING, srcW, srcH);
    CHECK(tex != NULL, "create texture");
    if (!tex) return 1;
    CHECK(SDL_SetTextureBlendMode(tex, SDL_BLENDMODE_NONE), "blend none");
    CHECK(SDL_SetTextureScaleMode(tex, SDL_SCALEMODE_PIXELART), "scale pixelart (game default)");
    CHECK(SDL_SetRenderLogicalPresentation(r, srcW, srcH, SDL_LOGICAL_PRESENTATION_LETTERBOX), "logical presentation");

    FILE *csv = fopen(csvfile, "w");
    if (!csv) { printf("FAIL: cannot write %s\n", csvfile); return 2; }
    fprintf(csv, "frame,update_ms,render_ms,present_ms,total_ms,rss_kb\n");

    int ww = 0, wh = 0;
    SDL_GetWindowSizeInPixels(w, &ww, &wh);
    printf("bench %s vsync=%d warmup=%d frames=%d src=%dx%d window=%dx%d (pixels %dx%d) format=%s native=%d\n",
           driver, vsync, warmup, frames, srcW, srcH, winW, winH, ww, wh, SDL_GetPixelFormatName(fmt), native);

    for (int i = 0; i < warmup + frames; i++) {
        double t0 = now_ms();
        bool ok_u = SDL_UpdateTexture(tex, NULL, src, srcW * 4);
        double t1 = now_ms();
        SDL_SetRenderDrawColor(r, 0, 0, 0, 255);
        bool ok_c = SDL_RenderClear(r);
        bool ok_r = SDL_RenderTexture(r, tex, NULL, NULL);
        double t2 = now_ms();
        bool ok_p = SDL_RenderPresent(r);
        double t3 = now_ms();
        if (!ok_u || !ok_c || !ok_r || !ok_p) {
            printf("FAIL: frame %d update=%d clear=%d render=%d present=%d [sdl: %s]\n",
                   i, ok_u, ok_c, ok_r, ok_p, SDL_GetError());
            failures++;
            break;
        }
        if (i >= warmup) {
            fprintf(csv, "%d,%.3f,%.3f,%.3f,%.3f,%ld\n", i - warmup, t1 - t0, t2 - t1, t3 - t2, t3 - t0, rss_kb());
        }
    }
    fclose(csv);
    printf("bench done: %s wrote %d frames to %s (failures so far: %d)\n", driver, frames, csvfile, failures);

    free(src);
    SDL_DestroyTexture(tex);
    SDL_DestroyRenderer(r);
    SDL_DestroyWindow(w);
    SDL_Quit();
    return failures ? 1 : 0;
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: probe modes | info <driver> | format <driver> <abgr8888|xbgr8888|auto> <game|layout|alphagrid> [W H] | scale <driver> <mode> <srcW> <srcH> <outW> <outH> <outfile> [infile.raw] | resize <driver> <prefix> | bench <driver> <vsync> <warmup> <frames> <srcW> <srcH> <winW> <winH> <csvfile>\n");
        return 2;
    }
    SDL_SetAppMetadata("s4-renderer-probe", "0.3", "org.example.s4rendererprobe");
    if (strcmp(argv[1], "modes") == 0) return mode_modes();
    if (argc < 3) {
        fprintf(stderr, "usage: probe modes | info <driver> | format <driver> <abgr8888|xbgr8888|auto> <game|layout|alphagrid> [W H] | scale <driver> <mode> <srcW> <srcH> <outW> <outH> <outfile> [infile.raw] | resize <driver> <prefix> | bench <driver> <vsync> <warmup> <frames> <srcW> <srcH> <winW> <winH> <csvfile>\n");
        return 2;
    }
    if (strcmp(argv[1], "info") == 0) return mode_info(argv[2]);
    if (strcmp(argv[1], "format") == 0 && argc >= 5) {
        int W = argc > 5 ? atoi(argv[5]) : 7;
        int H = argc > 6 ? atoi(argv[6]) : 5;
        return mode_format(argv[2], argv[3], argv[4], W, H);
    }
    if (strcmp(argv[1], "scale") == 0 && argc >= 9) return mode_scale(argv[2], argv[3], atoi(argv[4]), atoi(argv[5]), atoi(argv[6]), atoi(argv[7]), argv[8], argc > 9 ? argv[9] : NULL);
    if (strcmp(argv[1], "resize") == 0 && argc >= 4) return mode_resize(argv[2], argv[3]);
    if (strcmp(argv[1], "bench") == 0 && argc >= 11) return mode_bench(argv[2], atoi(argv[3]), atoi(argv[4]), atoi(argv[5]), atoi(argv[6]), atoi(argv[7]), atoi(argv[8]), atoi(argv[9]), argv[10]);
    fprintf(stderr, "bad arguments\n");
    return 2;
}
