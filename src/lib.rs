pub mod i18n;
pub mod theme;
pub mod timer;

#[cfg(target_os = "android")]
mod app;
#[cfg(target_os = "android")]
mod ffi;
#[cfg(target_os = "android")]
mod jni_bridge;
#[cfg(target_os = "android")]
mod renderer;

#[cfg(target_os = "android")]
mod android_entry {
    use std::ffi::{c_void, CString};
    use std::ptr;
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread::{self, JoinHandle};

    use crate::app::BusyaApp;
    use crate::ffi::*;
    use crate::jni_bridge::{new_global_ref, JniBridge};
    use crate::renderer::Renderer;

    struct SharedState {
        running: bool,
        thread_exited: bool,
        paused: bool,
        needs_redraw: bool,
        window: usize,
        window_gen: u64,
        window_ack: u64,
        input_queue: usize,
        input_gen: u64,
        input_ack: u64,
    }

    struct Shared {
        state: Mutex<SharedState>,
        cv: Condvar,
    }

    struct ExitGuard {
        shared: Arc<Shared>,
    }

    impl Drop for ExitGuard {
        fn drop(&mut self) {
            let mut s = self.shared.state.lock().unwrap();
            s.thread_exited = true;
            s.window_ack = s.window_gen;
            s.input_ack = s.input_gen;
            self.shared.cv.notify_all();
        }
    }

    struct AppInstance {
        shared: Arc<Shared>,
        thread: Option<JoinHandle<()>>,
    }

    struct EglState {
        display: EGLDisplay,
        context: EGLContext,
        surface: EGLSurface,
    }

    impl EglState {
        fn new(window: *mut ANativeWindow) -> Result<Self, &'static str> {
            unsafe {
                let display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
                if display == EGL_NO_DISPLAY {
                    return Err("eglGetDisplay failed");
                }
                let mut maj = 0;
                let mut min = 0;
                if eglInitialize(display, &mut maj, &mut min) == EGL_FALSE {
                    return Err("eglInitialize failed");
                }

                let attribs = [
                    EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
                    EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                    EGL_RED_SIZE, 8,
                    EGL_GREEN_SIZE, 8,
                    EGL_BLUE_SIZE, 8,
                    EGL_ALPHA_SIZE, 8,
                    EGL_DEPTH_SIZE, 0,
                    EGL_NONE,
                ];
                let mut config: EGLConfig = ptr::null_mut();
                let mut num_configs: EGLint = 0;
                if eglChooseConfig(display, attribs.as_ptr(), &mut config, 1, &mut num_configs)
                    == EGL_FALSE
                    || num_configs < 1
                {
                    eglTerminate(display);
                    return Err("eglChooseConfig failed");
                }

                let mut format: EGLint = 0;
                eglGetConfigAttrib(display, config, EGL_NATIVE_VISUAL_ID, &mut format);
                ANativeWindow_setBuffersGeometry(window, 0, 0, format);

                let surface = eglCreateWindowSurface(
                    display,
                    config,
                    window as EGLNativeWindowType,
                    ptr::null(),
                );
                if surface == EGL_NO_SURFACE {
                    eglTerminate(display);
                    return Err("eglCreateWindowSurface failed");
                }

                let ctx_attribs = [EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE];
                let context = eglCreateContext(display, config, EGL_NO_CONTEXT, ctx_attribs.as_ptr());
                if context == EGL_NO_CONTEXT {
                    eglDestroySurface(display, surface);
                    eglTerminate(display);
                    return Err("eglCreateContext failed");
                }

                if eglMakeCurrent(display, surface, surface, context) == EGL_FALSE {
                    eglDestroyContext(display, context);
                    eglDestroySurface(display, surface);
                    eglTerminate(display);
                    return Err("eglMakeCurrent failed");
                }

                eglSwapInterval(display, 1);

                Ok(Self {
                    display,
                    context,
                    surface,
                })
            }
        }

        fn size(&self, window: *mut ANativeWindow) -> (i32, i32) {
            unsafe {
                let mut w: EGLint = 0;
                let mut h: EGLint = 0;
                eglQuerySurface(self.display, self.surface, EGL_WIDTH, &mut w);
                eglQuerySurface(self.display, self.surface, EGL_HEIGHT, &mut h);
                if w <= 0 || h <= 0 {
                    w = ANativeWindow_getWidth(window);
                    h = ANativeWindow_getHeight(window);
                }
                (w.max(1), h.max(1))
            }
        }

        fn swap(&self) {
            unsafe {
                eglSwapBuffers(self.display, self.surface);
            }
        }
    }

    impl Drop for EglState {
        fn drop(&mut self) {
            unsafe {
                eglMakeCurrent(self.display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
                eglDestroyContext(self.display, self.context);
                eglDestroySurface(self.display, self.surface);
                eglTerminate(self.display);
            }
        }
    }

    fn log_info(msg: &str) {
        if let (Ok(tag), Ok(cmsg)) = (CString::new("BusyaTimer"), CString::new(msg)) {
            unsafe {
                __android_log_print(ANDROID_LOG_INFO, tag.as_ptr(), cmsg.as_ptr());
            }
        }
    }

    fn log_err(msg: &str) {
        if let (Ok(tag), Ok(cmsg)) = (CString::new("BusyaTimer"), CString::new(msg)) {
            unsafe {
                __android_log_print(ANDROID_LOG_ERROR, tag.as_ptr(), cmsg.as_ptr());
            }
        }
    }

    fn render_loop(shared: Arc<Shared>, vm_addr: usize, activity_global: usize) {
        let _guard = ExitGuard {
            shared: Arc::clone(&shared),
        };
        let vm = vm_addr as *mut JavaVM;
        let act = activity_global as jobject;

        let Some(jni) = (unsafe { JniBridge::attach(vm, act) }) else {
            log_err("Failed to attach JNI bridge");
            return;
        };
        log_info("JNI attached");

        let density = jni.density();
        let mut app = BusyaApp::new(jni.prefs_dir());
        let looper = unsafe { ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS) };

        let mut egl: Option<EglState> = None;
        let mut renderer: Option<Renderer> = None;
        let mut current_window: *mut ANativeWindow = ptr::null_mut();
        let mut current_input: *mut AInputQueue = ptr::null_mut();
        let mut seen_win_gen = 0u64;
        let mut seen_inp_gen = 0u64;
        let mut last_size = (0i32, 0i32);

        loop {
            let (running, paused, needs_redraw, win_ptr, win_gen, inp_ptr, inp_gen) = {
                let mut s = shared.state.lock().unwrap();
                let nr = s.needs_redraw;
                s.needs_redraw = false;
                (
                    s.running,
                    s.paused,
                    nr,
                    s.window as *mut ANativeWindow,
                    s.window_gen,
                    s.input_queue as *mut AInputQueue,
                    s.input_gen,
                )
            };

            if !running {
                break;
            }
            if needs_redraw {
                app.dirty = true;
            }

            if inp_gen != seen_inp_gen {
                if !current_input.is_null() {
                    unsafe { AInputQueue_detachLooper(current_input) };
                }
                current_input = inp_ptr;
                if !current_input.is_null() && !looper.is_null() {
                    unsafe {
                        AInputQueue_attachLooper(current_input, looper, 1, None, ptr::null_mut());
                    }
                }
                seen_inp_gen = inp_gen;
                let mut s = shared.state.lock().unwrap();
                s.input_ack = seen_inp_gen;
                shared.cv.notify_all();
            }

            if win_gen != seen_win_gen {
                renderer = None;
                egl = None;
                current_window = win_ptr;
                last_size = (0, 0);
                if !current_window.is_null() {
                    match EglState::new(current_window) {
                        Ok(state) => {
                            log_info("EGL initialized");
                            match Renderer::new() {
                                Ok(ren) => {
                                    log_info("Renderer initialized");
                                    renderer = Some(ren);
                                }
                                Err(e) => log_err(&format!("Renderer init error: {e}")),
                            }
                            egl = Some(state);
                            app.dirty = true;
                        }
                        Err(e) => log_err(&format!("EGL init error: {e}")),
                    }
                }
                seen_win_gen = win_gen;
                let mut s = shared.state.lock().unwrap();
                s.window_ack = seen_win_gen;
                shared.cv.notify_all();
            }

            // Poll input events
            let timeout_ms = if paused || current_window.is_null() {
                50
            } else if app.timer.is_running || app.dirty {
                0
            } else {
                16
            };
            unsafe {
                let mut fd = 0;
                let mut events = 0;
                let mut data = ptr::null_mut();
                ALooper_pollOnce(timeout_ms, &mut fd, &mut events, &mut data);
            }

            if !current_input.is_null() {
                unsafe {
                    let mut event: *mut AInputEvent = ptr::null_mut();
                    while AInputQueue_getEvent(current_input, &mut event) >= 0 {
                        if AInputQueue_preDispatchEvent(current_input, event) != 0 {
                            continue;
                        }
                        let mut handled = 0;
                        let etype = AInputEvent_getType(event);
                        if etype == AINPUT_EVENT_TYPE_MOTION {
                            let action = AMotionEvent_getAction(event) & AMOTION_EVENT_ACTION_MASK;
                            let x = AMotionEvent_getX(event, 0);
                            let y = AMotionEvent_getY(event, 0);
                            match action {
                                AMOTION_EVENT_ACTION_DOWN => app.on_touch_down(x, y),
                                AMOTION_EVENT_ACTION_MOVE => app.on_touch_move(x, y),
                                AMOTION_EVENT_ACTION_UP | AMOTION_EVENT_ACTION_CANCEL => {
                                    app.on_touch_up(x, y, &jni);
                                }
                                _ => {}
                            }
                            handled = 1;
                        } else if etype == AINPUT_EVENT_TYPE_KEY {
                            if AKeyEvent_getAction(event) == AKEY_EVENT_ACTION_UP
                                && AKeyEvent_getKeyCode(event) == AKEYCODE_BACK
                            {
                                if app.on_back() {
                                    handled = 1;
                                }
                            }
                        }
                        AInputQueue_finishEvent(current_input, event, handled);
                    }
                }
            }

            app.tick(&jni);

            if !paused && !current_window.is_null() {
                if let Some(e) = &egl {
                    let sz = e.size(current_window);
                    if sz != last_size {
                        last_size = sz;
                        app.dirty = true;
                    }
                    if app.dirty {
                        if let Some(ren) = &mut renderer {
                            app.render(ren, &jni, sz.0, sz.1, density);
                        } else {
                            let bg = app.theme.palette().bg;
                            unsafe {
                                glViewport(0, 0, sz.0, sz.1);
                                glClearColor(bg[0], bg[1], bg[2], bg[3]);
                                glClear(GL_COLOR_BUFFER_BIT);
                            }
                            app.dirty = false;
                        }
                        e.swap();
                    }
                }
            }
        }

        if !current_input.is_null() {
            unsafe { AInputQueue_detachLooper(current_input) };
        }
        drop(renderer);
        drop(egl);
    }

    unsafe fn get_inst<'a>(activity: *mut ANativeActivity) -> &'a mut AppInstance {
        &mut *((*activity).instance as *mut AppInstance)
    }

    unsafe extern "C" fn on_resume(activity: *mut ANativeActivity) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.paused = false;
        s.needs_redraw = true;
        inst.shared.cv.notify_all();
    }

    unsafe extern "C" fn on_pause(activity: *mut ANativeActivity) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.paused = true;
        inst.shared.cv.notify_all();
    }

    unsafe extern "C" fn on_window_resized(
        activity: *mut ANativeActivity,
        _window: *mut ANativeWindow,
    ) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.needs_redraw = true;
        inst.shared.cv.notify_all();
    }

    unsafe extern "C" fn on_window_redraw_needed(
        activity: *mut ANativeActivity,
        _window: *mut ANativeWindow,
    ) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.needs_redraw = true;
        inst.shared.cv.notify_all();
    }

    unsafe extern "C" fn on_window_created(
        activity: *mut ANativeActivity,
        window: *mut ANativeWindow,
    ) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.window = window as usize;
        s.window_gen += 1;
        s.needs_redraw = true;
        let gen = s.window_gen;
        inst.shared.cv.notify_all();
        while s.running && !s.thread_exited && s.window_ack < gen {
            s = inst.shared.cv.wait(s).unwrap();
        }
    }

    unsafe extern "C" fn on_window_destroyed(
        activity: *mut ANativeActivity,
        _window: *mut ANativeWindow,
    ) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.window = 0;
        s.window_gen += 1;
        let gen = s.window_gen;
        inst.shared.cv.notify_all();
        while s.running && !s.thread_exited && s.window_ack < gen {
            s = inst.shared.cv.wait(s).unwrap();
        }
    }

    unsafe extern "C" fn on_input_created(
        activity: *mut ANativeActivity,
        queue: *mut AInputQueue,
    ) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.input_queue = queue as usize;
        s.input_gen += 1;
        let gen = s.input_gen;
        inst.shared.cv.notify_all();
        while s.running && !s.thread_exited && s.input_ack < gen {
            s = inst.shared.cv.wait(s).unwrap();
        }
    }

    unsafe extern "C" fn on_input_destroyed(
        activity: *mut ANativeActivity,
        _queue: *mut AInputQueue,
    ) {
        let inst = get_inst(activity);
        let mut s = inst.shared.state.lock().unwrap();
        s.input_queue = 0;
        s.input_gen += 1;
        let gen = s.input_gen;
        inst.shared.cv.notify_all();
        while s.running && !s.thread_exited && s.input_ack < gen {
            s = inst.shared.cv.wait(s).unwrap();
        }
    }

    unsafe extern "C" fn on_destroy(activity: *mut ANativeActivity) {
        let mut inst = Box::from_raw((*activity).instance as *mut AppInstance);
        (*activity).instance = ptr::null_mut();
        {
            let mut s = inst.shared.state.lock().unwrap();
            s.running = false;
            inst.shared.cv.notify_all();
        }
        if let Some(th) = inst.thread.take() {
            let _ = th.join();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn ANativeActivity_onCreate(
        activity: *mut ANativeActivity,
        _saved_state: *mut c_void,
        _saved_state_size: usize,
    ) {
        log_info("ANativeActivity_onCreate");
        let cb = &mut *(*activity).callbacks;
        cb.onResume = Some(on_resume);
        cb.onPause = Some(on_pause);
        cb.onDestroy = Some(on_destroy);
        cb.onNativeWindowCreated = Some(on_window_created);
        cb.onNativeWindowResized = Some(on_window_resized);
        cb.onNativeWindowRedrawNeeded = Some(on_window_redraw_needed);
        cb.onNativeWindowDestroyed = Some(on_window_destroyed);
        cb.onInputQueueCreated = Some(on_input_created);
        cb.onInputQueueDestroyed = Some(on_input_destroyed);

        let activity_global = new_global_ref((*activity).env, (*activity).clazz) as usize;
        let vm_addr = (*activity).vm as usize;

        let shared = Arc::new(Shared {
            state: Mutex::new(SharedState {
                running: true,
                thread_exited: false,
                paused: false,
                needs_redraw: true,
                window: 0,
                window_gen: 0,
                window_ack: 0,
                input_queue: 0,
                input_gen: 0,
                input_ack: 0,
            }),
            cv: Condvar::new(),
        });

        let thread_shared = Arc::clone(&shared);
        let thread = thread::spawn(move || {
            render_loop(thread_shared, vm_addr, activity_global);
        });

        let inst = Box::new(AppInstance {
            shared,
            thread: Some(thread),
        });
        (*activity).instance = Box::into_raw(inst) as *mut c_void;
    }
}
