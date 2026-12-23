//! Safe Rust wrapper around the thin Java platform host (`org.busya.timer.MainActivity`).

use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr;

use crate::ffi::*;

pub struct JniBridge {
    vm: *mut JavaVM,
    activity: jobject, // global ref
    env: *mut JNIEnv,
    m_get_density: jmethodID,
    m_get_elapsed: jmethodID,
    m_get_prefs_dir: jmethodID,
    m_apply_system_bars: jmethodID,
    m_set_keep_screen_on: jmethodID,
    m_start_service: jmethodID,
    m_stop_service: jmethodID,
    m_play_alarm: jmethodID,
    m_open_url: jmethodID,
    m_render_text: jmethodID,
}

unsafe fn fn_slot<T: Copy>(table: *const *const c_void, idx: usize) -> T {
    let ptr: *const c_void = *table.add(idx);
    std::mem::transmute_copy(&ptr)
}

impl JniBridge {
    /// Attaches the current native render thread to the JVM and caches method IDs.
    pub unsafe fn attach(vm: *mut JavaVM, activity_global: jobject) -> Option<Self> {
        let mut env: *mut JNIEnv = ptr::null_mut();
        let attach: unsafe extern "C" fn(*mut JavaVM, *mut *mut JNIEnv, *mut c_void) -> jint =
            fn_slot((*vm).functions, JNI_VM_ATTACH_CURRENT_THREAD);
        if attach(vm, &mut env, ptr::null_mut()) != JNI_OK || env.is_null() {
            return None;
        }

        let get_cls: unsafe extern "C" fn(*mut JNIEnv, jobject) -> jclass =
            fn_slot((*env).functions, JNI_GET_OBJECT_CLASS);
        let cls = get_cls(env, activity_global);
        if cls.is_null() {
            return None;
        }

        let get_mid = |name: &str, sig: &str| -> jmethodID {
            let cname = CString::new(name).unwrap();
            let csig = CString::new(sig).unwrap();
            let f: unsafe extern "C" fn(*mut JNIEnv, jclass, *const c_char, *const c_char) -> jmethodID =
                fn_slot((*env).functions, JNI_GET_METHOD_ID);
            let mid = f(env, cls, cname.as_ptr(), csig.as_ptr());
            clear_exc(env);
            mid
        };

        let bridge = Self {
            vm,
            activity: activity_global,
            env,
            m_get_density: get_mid("getDensity", "()F"),
            m_get_elapsed: get_mid("getElapsedRealtimeMs", "()J"),
            m_get_prefs_dir: get_mid("getPrefsDir", "()Ljava/lang/String;"),
            m_apply_system_bars: get_mid("applySystemBars", "(IZ)V"),
            m_set_keep_screen_on: get_mid("setKeepScreenOn", "(Z)V"),
            m_start_service: get_mid("startTimerService", "(JLjava/lang/String;Ljava/lang/String;)V"),
            m_stop_service: get_mid("stopTimerService", "()V"),
            m_play_alarm: get_mid("playAlarm", "()V"),
            m_open_url: get_mid("openUrl", "(Ljava/lang/String;)V"),
            m_render_text: get_mid("renderTextRgba", "(Ljava/lang/String;FIII)[I"),
        };

        delete_local(env, cls);
        Some(bridge)
    }

    pub fn density(&self) -> f32 {
        if self.m_get_density.is_null() {
            return 2.5;
        }
        unsafe {
            let f: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, *const jvalue) -> jfloat =
                fn_slot((*self.env).functions, JNI_CALL_FLOAT_METHOD_A);
            let v = f(self.env, self.activity, self.m_get_density, ptr::null());
            clear_exc(self.env);
            if v > 0.5 && v < 10.0 { v } else { 2.5 }
        }
    }

    pub fn elapsed_realtime_ms(&self) -> i64 {
        if self.m_get_elapsed.is_null() {
            return 0;
        }
        unsafe {
            let f: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, *const jvalue) -> jlong =
                fn_slot((*self.env).functions, JNI_CALL_LONG_METHOD_A);
            let v = f(self.env, self.activity, self.m_get_elapsed, ptr::null());
            clear_exc(self.env);
            v
        }
    }

    pub fn prefs_dir(&self) -> Option<String> {
        if self.m_get_prefs_dir.is_null() {
            return None;
        }
        unsafe {
            let f: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, *const jvalue) -> jobject =
                fn_slot((*self.env).functions, JNI_CALL_OBJECT_METHOD_A);
            let jstr = f(self.env, self.activity, self.m_get_prefs_dir, ptr::null());
            clear_exc(self.env);
            if jstr.is_null() {
                return None;
            }
            let get_chars: unsafe extern "C" fn(*mut JNIEnv, jstring, *mut jboolean) -> *const c_char =
                fn_slot((*self.env).functions, JNI_GET_STRING_UTF_CHARS);
            let rel_chars: unsafe extern "C" fn(*mut JNIEnv, jstring, *const c_char) =
                fn_slot((*self.env).functions, JNI_RELEASE_STRING_UTF_CHARS);
            let ptr = get_chars(self.env, jstr, ptr::null_mut());
            let out = if !ptr.is_null() {
                let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
                rel_chars(self.env, jstr, ptr);
                Some(s)
            } else {
                None
            };
            delete_local(self.env, jstr);
            out
        }
    }

    pub fn apply_system_bars(&self, argb: u32, light_icons: bool) {
        if self.m_apply_system_bars.is_null() {
            return;
        }
        let args = [
            jvalue { i: argb as i32 },
            jvalue { z: if light_icons { JNI_TRUE } else { JNI_FALSE } },
        ];
        unsafe {
            call_void(self.env, self.activity, self.m_apply_system_bars, args.as_ptr());
        }
    }

    pub fn set_keep_screen_on(&self, keep_on: bool) {
        if self.m_set_keep_screen_on.is_null() {
            return;
        }
        let args = [jvalue { z: if keep_on { JNI_TRUE } else { JNI_FALSE } }];
        unsafe {
            call_void(self.env, self.activity, self.m_set_keep_screen_on, args.as_ptr());
        }
    }

    pub fn start_timer_service(&self, target_elapsed_ms: i64, title: &str, stop_label: &str) {
        if self.m_start_service.is_null() {
            return;
        }
        unsafe {
            let jt = new_jstring(self.env, title);
            let js = new_jstring(self.env, stop_label);
            let args = [
                jvalue { j: target_elapsed_ms },
                jvalue { l: jt },
                jvalue { l: js },
            ];
            call_void(self.env, self.activity, self.m_start_service, args.as_ptr());
            if !jt.is_null() { delete_local(self.env, jt); }
            if !js.is_null() { delete_local(self.env, js); }
        }
    }

    pub fn stop_timer_service(&self) {
        if self.m_stop_service.is_null() {
            return;
        }
        unsafe {
            call_void(self.env, self.activity, self.m_stop_service, ptr::null());
        }
    }

    pub fn play_alarm(&self) {
        if self.m_play_alarm.is_null() {
            return;
        }
        unsafe {
            call_void(self.env, self.activity, self.m_play_alarm, ptr::null());
        }
    }

    pub fn open_url(&self, url: &str) {
        if self.m_open_url.is_null() {
            return;
        }
        unsafe {
            let ju = new_jstring(self.env, url);
            let args = [jvalue { l: ju }];
            call_void(self.env, self.activity, self.m_open_url, args.as_ptr());
            if !ju.is_null() { delete_local(self.env, ju); }
        }
    }

    /// Returns `(width, height, rgba_bytes)` rasterized by Android's system font & emoji engine.
    pub fn render_text_rgba(
        &self,
        text: &str,
        size_px: f32,
        argb: u32,
        weight: i32,
        align: i32,
    ) -> Option<(i32, i32, Vec<u8>)> {
        if self.m_render_text.is_null() || text.is_empty() {
            return None;
        }
        unsafe {
            let jt = new_jstring(self.env, text);
            if jt.is_null() {
                return None;
            }
            let args = [
                jvalue { l: jt },
                jvalue { f: size_px },
                jvalue { i: argb as i32 },
                jvalue { i: weight },
                jvalue { i: align },
            ];
            let call_obj: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, *const jvalue) -> jobject =
                fn_slot((*self.env).functions, JNI_CALL_OBJECT_METHOD_A);
            let arr = call_obj(self.env, self.activity, self.m_render_text, args.as_ptr());
            clear_exc(self.env);
            delete_local(self.env, jt);
            if arr.is_null() {
                return None;
            }

            let get_len: unsafe extern "C" fn(*mut JNIEnv, jobject) -> jsize =
                fn_slot((*self.env).functions, JNI_GET_ARRAY_LENGTH);
            let len = get_len(self.env, arr);
            if len < 3 {
                delete_local(self.env, arr);
                return None;
            }

            let mut buf = vec![0i32; len as usize];
            let get_region: unsafe extern "C" fn(*mut JNIEnv, jintArray, jsize, jsize, *mut jint) =
                fn_slot((*self.env).functions, JNI_GET_INT_ARRAY_REGION);
            get_region(self.env, arr, 0, len, buf.as_mut_ptr());
            clear_exc(self.env);
            delete_local(self.env, arr);

            let w = buf[0];
            let h = buf[1];
            let pixel_count = (w * h) as usize;
            if w <= 0 || h <= 0 || buf.len() < pixel_count + 2 {
                return None;
            }

            let mut bytes = Vec::with_capacity(pixel_count * 4);
            for &px in &buf[2..2 + pixel_count] {
                bytes.extend_from_slice(&px.to_le_bytes());
            }
            Some((w, h, bytes))
        }
    }
}

impl Drop for JniBridge {
    fn drop(&mut self) {
        unsafe {
            let detach: unsafe extern "C" fn(*mut JavaVM) -> jint =
                fn_slot((*self.vm).functions, JNI_VM_DETACH_CURRENT_THREAD);
            detach(self.vm);
        }
    }
}

pub unsafe fn new_global_ref(env: *mut JNIEnv, obj: jobject) -> jobject {
    let f: unsafe extern "C" fn(*mut JNIEnv, jobject) -> jobject =
        fn_slot((*env).functions, JNI_NEW_GLOBAL_REF);
    f(env, obj)
}

unsafe fn delete_local(env: *mut JNIEnv, obj: jobject) {
    let f: unsafe extern "C" fn(*mut JNIEnv, jobject) =
        fn_slot((*env).functions, JNI_DELETE_LOCAL_REF);
    f(env, obj);
}

unsafe fn call_void(env: *mut JNIEnv, obj: jobject, mid: jmethodID, args: *const jvalue) {
    let f: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, *const jvalue) =
        fn_slot((*env).functions, JNI_CALL_VOID_METHOD_A);
    f(env, obj, mid, args);
    clear_exc(env);
}

unsafe fn new_jstring(env: *mut JNIEnv, s: &str) -> jstring {
    let cs = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
    let f: unsafe extern "C" fn(*mut JNIEnv, *const c_char) -> jstring =
        fn_slot((*env).functions, JNI_NEW_STRING_UTF);
    let r = f(env, cs.as_ptr());
    clear_exc(env);
    r
}

unsafe fn clear_exc(env: *mut JNIEnv) {
    let check: unsafe extern "C" fn(*mut JNIEnv) -> jboolean =
        fn_slot((*env).functions, JNI_EXCEPTION_CHECK);
    if check(env) != 0 {
        let clear: unsafe extern "C" fn(*mut JNIEnv) =
            fn_slot((*env).functions, JNI_EXCEPTION_CLEAR);
        clear(env);
    }
}
