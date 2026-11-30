#include <stdlib.h>
#include <string.h>

#include <SDL3/SDL.h>
#include <SDL3/SDL_main.h>
#include <SDL3/SDL_metal.h>

#include "styro_rhi.h"

#define FRAMES_IN_FLIGHT 2

typedef struct App {
    SDL_Window *window;
    SDL_MetalView metalView; /* Apple platforms only */
    StyDevice *device;
    StyQueue *queue;
    StySwapchain *swapchain;
    StySwapchainInfo swapchainInfo;
    StySemaphore semaphore;
    StyPipeline pipeline;
    uint64_t frameIndex;
} App;

static void fail(const char *message) {
    SDL_LogError(SDL_LOG_CATEGORY_APPLICATION, "%s: %s", message, SDL_GetError());
    exit(EXIT_FAILURE);
}

static void check(StyResult result, const char *what) {
    if (result != STY_RESULT_SUCCESS) {
        SDL_LogError(SDL_LOG_CATEGORY_APPLICATION, "%s failed with StyResult %d", what, (int)result);
        exit(EXIT_FAILURE);
    }
}

static StyWindowSystemData getWindowSystemData(App *app) {
    const char *driver = SDL_GetCurrentVideoDriver();
    SDL_PropertiesID properties = SDL_GetWindowProperties(app->window);

    if (strcmp(driver, "cocoa") == 0 || strcmp(driver, "uikit") == 0) {
        app->metalView = SDL_Metal_CreateView(app->window);
        if (!app->metalView) {
            fail("SDL_Metal_CreateView");
        }
        return driver[0] == 'c' ? styWindowSystemDataFromAppKit(app->metalView)
                                : styWindowSystemDataFromUiKit(app->metalView);
    }
    if (strcmp(driver, "windows") == 0) {
        void *hwnd = SDL_GetPointerProperty(properties, SDL_PROP_WINDOW_WIN32_HWND_POINTER, NULL);
        void *hinstance = SDL_GetPointerProperty(properties, SDL_PROP_WINDOW_WIN32_INSTANCE_POINTER, NULL);
        return styWindowSystemDataFromWin32((ptrdiff_t)hwnd, (ptrdiff_t)hinstance);
    }
    if (strcmp(driver, "wayland") == 0) {
        return styWindowSystemDataFromWayland(
            SDL_GetPointerProperty(properties, SDL_PROP_WINDOW_WAYLAND_DISPLAY_POINTER, NULL),
            SDL_GetPointerProperty(properties, SDL_PROP_WINDOW_WAYLAND_SURFACE_POINTER, NULL));
    }
    if (strcmp(driver, "x11") == 0) {
        return styWindowSystemDataFromXlib(
            SDL_GetPointerProperty(properties, SDL_PROP_WINDOW_X11_DISPLAY_POINTER, NULL),
            (int32_t)SDL_GetNumberProperty(properties, SDL_PROP_WINDOW_X11_SCREEN_NUMBER, 0),
            (uint64_t)SDL_GetNumberProperty(properties, SDL_PROP_WINDOW_X11_WINDOW_NUMBER, 0));
    }

    SDL_SetError("unsupported video driver '%s'", driver);
    fail("getWindowSystemData");
    return (StyWindowSystemData){0};
}

static StySurfaceFormat chooseSurfaceFormat(const StyDevice *device,
                                            const StyWindowSystemData *windowData) {
    uint32_t count = 0;
    check(styEnumerateSurfaceFormats(device, windowData, &count, NULL),
          "styEnumerateSurfaceFormats");
    StySurfaceFormat *formats = SDL_calloc(count, sizeof *formats);
    if (!formats) {
        fail("SDL_calloc");
    }
    check(styEnumerateSurfaceFormats(device, windowData, &count, formats),
          "styEnumerateSurfaceFormats");

    for (uint32_t i = 0; i < count; i++) {
        if (formats[i].colorSpace == STY_COLOR_SPACE_SRGB_NONLINEAR) {
            StySurfaceFormat format = formats[i];
            SDL_free(formats);
            return format;
        }
    }

    SDL_SetError("no SDR capable surface");
    fail("chooseSurfaceFormat");
    return (StySurfaceFormat){0};
}

/* Loads `triangle.spv` from the directory of the executable */
static StyPipeline createPipeline(StyDevice *device, StyFormat colorFormat) {
    char *path = NULL;
    if (SDL_asprintf(&path, "%striangle.spv", SDL_GetBasePath()) < 0) {
        fail("SDL_asprintf");
    }
    size_t size = 0;
    void *code = SDL_LoadFile(path, &size);
    if (!code) {
        fail("SDL_LoadFile");
    }

    StyShaderIR vertex = {.codeSize = size, .pCode = code, .pEntryPoint = "triangle_vert"};
    StyShaderIR fragment = {.codeSize = size, .pCode = code, .pEntryPoint = "triangle_frag"};
    StyRasterInfo rasterInfo = {
        .topology = STY_TOPOLOGY_TRIANGLE_LIST,
        .cull = STY_CULL_NONE,
        .samples = STY_SAMPLE_COUNT_X1,
        .colorFormatCount = 1,
        .pColorFormats = &colorFormat,
        .depthFormat = STY_FORMAT_UNDEFINED,
        .stencilFormat = STY_FORMAT_UNDEFINED,
    };

    StyPipeline pipeline;
    styCreateGraphicsPipeline(device, &vertex, &fragment, &rasterInfo, &pipeline);

    SDL_free(code);
    SDL_free(path);
    return pipeline;
}

static void init(App *app) {
    if (!SDL_Init(SDL_INIT_VIDEO)) {
        fail("SDL_Init");
    }

    SDL_WindowFlags flags = SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY;
#ifdef SDL_PLATFORM_APPLE
    flags |= SDL_WINDOW_METAL;
#endif
    app->window = SDL_CreateWindow("triangle", 800, 600, flags);
    if (!app->window) {
        fail("SDL_CreateWindow");
    }

    StyWindowSystemData windowData = getWindowSystemData(app);

    StyDeviceCreateInfo deviceInfo = {
        .deviceIndex = 0,
        .windowSystem = windowData.windowSystem,
    };
    styCreateDevice(&deviceInfo, &app->device);

    StySurfaceFormat surfaceFormat = chooseSurfaceFormat(app->device, &windowData);

    styCreateQueue(app->device, STY_QUEUE_TYPE_GRAPHICS, FRAMES_IN_FLIGHT, 1, &app->queue);

    int width = 0, height = 0;
    SDL_GetWindowSizeInPixels(app->window, &width, &height);
    app->swapchainInfo = (StySwapchainInfo){
        .size = FRAMES_IN_FLIGHT,
        .format = surfaceFormat.format,
        .colorSpace = surfaceFormat.colorSpace,
        .preferredExtent = {(uint32_t)width, (uint32_t)height},
    };
    check(styCreateSwapchain(app->device, app->queue, &windowData, &app->swapchainInfo,
                             &app->swapchain),
          "styCreateSwapchain");

    styCreateSemaphore(app->device, 0, &app->semaphore);
    app->pipeline = createPipeline(app->device, surfaceFormat.format);
    app->frameIndex = 1;
}

static void recreateSwapchain(App *app) {
    int width = 0, height = 0;
    SDL_GetWindowSizeInPixels(app->window, &width, &height);
    if (width <= 0 || height <= 0) {
        return;
    }
    app->swapchainInfo.preferredExtent[0] = (uint32_t)width;
    app->swapchainInfo.preferredExtent[1] = (uint32_t)height;
    check(styRecreateSwapchain(app->swapchain, &app->swapchainInfo), "styRecreateSwapchain");
}

static void drawFrame(App *app) {
    uint32_t commandPool = (uint32_t)(app->frameIndex % FRAMES_IN_FLIGHT);

    if (app->frameIndex > FRAMES_IN_FLIGHT) {
        styWaitSemaphore(app->device, app->semaphore, app->frameIndex - FRAMES_IN_FLIGHT);
    }

    StyGpuImage swapchainImage;
    StyResult result = styAcquireNextImage(app->swapchain, &swapchainImage);
    if (result == STY_RESULT_ERROR_SWAPCHAIN_OUT_OF_DATE) {
        recreateSwapchain(app);
        return;
    }
    check(result, "styAcquireNextImage");

    StyCommandBuffer *commandBuffer;
    styQueueBeginRecording(app->queue, commandPool, &commandBuffer);
    styCmdBeginPresenting(commandBuffer, swapchainImage);

    StyAttachment colorAttachment = {
        .image = swapchainImage,
        .loadOp = STY_LOAD_OP_CLEAR,
        .storeOp = STY_STORE_OP_STORE,
        .clearValue = {.color = {0.0f, 0.0f, 0.0f, 1.0f}},
    };
    StyRenderingInfo renderingInfo = {
        .colorAttachmentCount = 1,
        .pColorAttachments = &colorAttachment,
    };
    styCmdBeginRendering(commandBuffer, &renderingInfo);
    styCmdSetPipeline(commandBuffer, STY_PIPELINE_BIND_POINT_GRAPHICS, app->pipeline);
    styCmdDraw(commandBuffer, 0, NULL, 3, 1);
    styCmdEndRendering(commandBuffer);

    styCmdSignalAfter(commandBuffer, STY_STAGE_BOTTOM_OF_PIPE, app->semaphore,
                          app->frameIndex);

    check(styQueueSubmit(app->queue, 1, &commandBuffer), "styQueueSubmit");
    styDestroyCommandBuffer(commandBuffer);
    app->frameIndex++;

    result = styPresentSwapchain(app->swapchain, swapchainImage);
    if (result == STY_RESULT_ERROR_SWAPCHAIN_OUT_OF_DATE) {
        recreateSwapchain(app);
        return;
    }
    check(result, "styPresentSwapchain");
}

static void shutdown(App *app) {
    if (app->frameIndex > 1) {
        styWaitSemaphore(app->device, app->semaphore, app->frameIndex - 1);
    }

    styDestroySwapchain(app->swapchain);
    styDestroyPipeline(app->device, app->pipeline);
    styDestroySemaphore(app->device, app->semaphore);
    styDestroyQueue(app->queue);
    styDestroyDevice(app->device);

    if (app->metalView) {
        SDL_Metal_DestroyView(app->metalView);
    }
    SDL_DestroyWindow(app->window);
    SDL_Quit();
}

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;

    App app = {0};
    init(&app);

    bool running = true;
    while (running) {
        SDL_Event event;
        while (SDL_PollEvent(&event)) {
            if (event.type == SDL_EVENT_QUIT) {
                running = false;
            } else if (event.type == SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED) {
                recreateSwapchain(&app);
            }
        }

        if (!running) {
            break;
        }
        if (SDL_GetWindowFlags(app.window) & SDL_WINDOW_MINIMIZED) {
            SDL_Delay(10);
        } else {
            drawFrame(&app);
        }
    }

    shutdown(&app);
    return EXIT_SUCCESS;
}
