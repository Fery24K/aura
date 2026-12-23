//! ANR FG (Apex Neural Rendering): frame generation by a small neural network, one of [`crate::dlssfg`]'s generators.
//!
//! It is a library of its maker's, not in the package: the launcher puts it in `engine\anr`, from the maker's own
//! release. It answers as a DLSS-G provider of NVIDIA's NGX does (`NVSDK_NGX_D3D12_*`) and runs on cards of any maker;
//! without NGX's core there is nobody to make the parameter map it reads, so [`Values`] is ours.
//!
//! It is given what MVFG is given ([`crate::mvfg::Frame`]), and the camera.

use std::collections::HashMap;
use std::ffi::{CStr, c_void};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::core::Interface;

use crate::dlss::{CreateFeature, EvaluateFeature, ReleaseFeature, export, lock, succeeded, wide};

/// The most frames generated to one of the title's.
/// shortcut: the library does up to five; as [`crate::mvfg::MOST`], raise it when the pacer holds a queue.
pub(crate) const MOST: u32 = 1;

/// `NVSDK_NGX_Feature_FrameGeneration`.
const FEATURE: i32 = 11;
/// `NVSDK_NGX_Version_API`.
const VERSION: u32 = 0x15;
/// `NVSDK_NGX_Result_FAIL_UnsupportedParameter`.
const NOT_THERE: u32 = 0xBAD0_0010;

type InitExt = unsafe extern "C" fn(app: u64, data: *const u16, device: *mut c_void, version: u32, params: *const c_void) -> u32;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Value {
    Whole(i64),
    Real(f64),
    Pointer(usize),
}

/// `NVSDK_NGX_Parameter`: its table first, as a C++ object.
#[repr(C)]
struct Values {
    table: *const [usize; 17],
    held: Mutex<HashMap<Vec<u8>, Value>>,
}

impl Values {
    fn new() -> Box<Values> {
        Box::new(Values { table: &TABLE.0, held: Mutex::default() })
    }

    fn set(&self, name: &CStr, value: Value) {
        self.held.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_bytes().to_vec(), value);
    }

    fn whole(&self, name: &CStr, value: u32) {
        self.set(name, Value::Whole(i64::from(value)));
    }

    fn real(&self, name: &CStr, value: f32) {
        self.set(name, Value::Real(f64::from(value)));
    }

    fn resource(&self, name: &CStr, value: Option<&ID3D12Resource>) {
        self.set(name, Value::Pointer(value.map_or(0, |r| r.as_raw() as usize)));
    }

    fn as_params(&self) -> *mut crate::dlss::Params {
        std::ptr::from_ref(self).cast_mut().cast()
    }
}

/// What the library asked for and did not find, for a test's or a trace's eyes.
fn missed(name: &[u8]) {
    static SAID: Mutex<Option<std::collections::HashSet<Vec<u8>>>> = Mutex::new(None);
    if SAID.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(name.to_vec()) {
        tracing::debug!(name = %String::from_utf8_lossy(name), "ANR frame generation: a parameter not given");
    }
}

macro_rules! setter {
    ($name:ident, $kind:ty, $value:ident => $make:expr) => {
        unsafe extern "C" fn $name(this: *const Values, name: *const i8, $value: $kind) {
            // SAFETY: the library gives back our own object and a terminated name.
            unsafe { (*this).set(CStr::from_ptr(name.cast()), $make) };
        }
    };
}

macro_rules! getter {
    ($name:ident, $kind:ty, $value:ident => $make:expr) => {
        unsafe extern "C" fn $name(this: *const Values, name: *const i8, out: *mut $kind) -> u32 {
            // SAFETY: as the setters; `out` is for one value of the overload's kind.
            unsafe {
                let name = CStr::from_ptr(name.cast()).to_bytes();
                let found = (*this).held.lock().unwrap_or_else(|e| e.into_inner()).get(name).copied();
                let Some($value) = found else {
                    missed(name);
                    return NOT_THERE;
                };
                out.write($make);
            }
            1
        }
    };
}

impl Value {
    fn as_whole(self) -> i64 {
        match self {
            Value::Whole(v) => v,
            Value::Real(v) => v as i64,
            Value::Pointer(v) => v as i64,
        }
    }

    fn as_real(self) -> f64 {
        match self {
            Value::Real(v) => v,
            other => other.as_whole() as f64,
        }
    }

    fn as_pointer(self) -> *mut c_void {
        match self {
            Value::Pointer(v) => v as *mut c_void,
            _ => std::ptr::null_mut(),
        }
    }
}

setter!(set_pointer, *mut c_void, v => Value::Pointer(v as usize));
setter!(set_i32, i32, v => Value::Whole(i64::from(v)));
setter!(set_u32, u32, v => Value::Whole(i64::from(v)));
setter!(set_f64, f64, v => Value::Real(v));
setter!(set_f32, f32, v => Value::Real(f64::from(v)));
setter!(set_u64, u64, v => Value::Whole(v as i64));
getter!(get_pointer, *mut c_void, v => v.as_pointer());
getter!(get_i32, i32, v => v.as_whole() as i32);
getter!(get_u32, u32, v => v.as_whole() as u32);
getter!(get_f64, f64, v => v.as_real());
getter!(get_f32, f32, v => v.as_real() as f32);
getter!(get_u64, u64, v => v.as_whole() as u64);

unsafe extern "C" fn reset(this: *const Values) {
    // SAFETY: our own object.
    unsafe { (*this).held.lock().unwrap_or_else(|e| e.into_inner()).clear() };
}

/// The object's functions, each name's overloads in the reverse of their declared order, as MSVC lays them out
/// (`crate::dlss::Layout`).
struct Table([usize; 17]);
static TABLE: std::sync::LazyLock<Table> = std::sync::LazyLock::new(|| {
    Table([
        set_pointer as *const () as usize,
        set_pointer as *const () as usize,
        set_pointer as *const () as usize,
        set_i32 as *const () as usize,
        set_u32 as *const () as usize,
        set_f64 as *const () as usize,
        set_f32 as *const () as usize,
        set_u64 as *const () as usize,
        get_pointer as *const () as usize,
        get_pointer as *const () as usize,
        get_pointer as *const () as usize,
        get_i32 as *const () as usize,
        get_u32 as *const () as usize,
        get_f64 as *const () as usize,
        get_f32 as *const () as usize,
        get_u64 as *const () as usize,
        reset as *const () as usize,
    ])
});

struct Library {
    init: InitExt,
    create: CreateFeature,
    evaluate: EvaluateFeature,
    release: ReleaseFeature,
    folder: std::path::PathBuf,
}

/// The library, loaded once; or why it is not there.
fn library() -> Result<&'static Library, String> {
    static LIBRARY: OnceLock<Result<Library, String>> = OnceLock::new();
    LIBRARY.get_or_init(load).as_ref().map_err(Clone::clone)
}

/// `LARP_ANR_PATH`, or `anr` beside the program.
fn folder() -> Option<std::path::PathBuf> {
    let asked = std::env::var_os("LARP_ANR_PATH").filter(|p| !p.is_empty()).map(std::path::PathBuf::from);
    asked.or_else(|| Some(std::env::current_exe().ok()?.with_file_name("anr")))
}

/// Whether the library's file is there.
pub(crate) fn installed() -> bool {
    folder().is_some_and(|f| f.join("nvngx_dlssg.dll").is_file())
}

fn load() -> Result<Library, String> {
    use windows_sys::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};
    let folder = folder().ok_or("no folder of the program's")?;
    let path = folder.join("nvngx_dlssg.dll");
    if !path.is_file() {
        return Err("no anr\\nvngx_dlssg.dll beside aura.exe (the launcher's home page downloads it)".to_owned());
    }
    let w = wide(&path.to_string_lossy());
    // SAFETY: a terminated, absolute path; its own folder is searched for what it needs.
    let module = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) } as usize;
    if module == 0 {
        return Err(format!("{} does not load: {}", path.display(), std::io::Error::last_os_error()));
    }
    // SAFETY: the library's exports, of these signatures (`nvsdk_ngx.h`).
    unsafe {
        Ok(Library {
            init: std::mem::transmute::<usize, InitExt>(export(module, c"NVSDK_NGX_D3D12_Init_Ext")?),
            create: std::mem::transmute::<usize, CreateFeature>(export(module, c"NVSDK_NGX_D3D12_CreateFeature")?),
            evaluate: std::mem::transmute::<usize, EvaluateFeature>(export(module, c"NVSDK_NGX_D3D12_EvaluateFeature")?),
            release: std::mem::transmute::<usize, ReleaseFeature>(export(module, c"NVSDK_NGX_D3D12_ReleaseFeature")?),
            folder,
        })
    }
}

/// The camera of the frame: matrices of row vectors, as [`crate::dlssfg::View`]'s.
pub(crate) struct Camera {
    pub to_clip: [[f32; 4]; 4],
    pub from_clip: [[f32; 4]; 4],
    pub to_previous: [[f32; 4]; 4],
    pub from_previous: [[f32; 4]; 4],
    /// Right, up, forward and the position.
    pub axes: [[f32; 3]; 4],
    pub fov: f32,
    pub aspect: f32,
    pub jitter: [f32; 2],
    /// The part of the depth texture in use: the vectors can have the output's size, the depth never does.
    pub depth: [u32; 2],
}

/// The library's feature, made for one size of picture.
pub(crate) struct Context {
    library: &'static Library,
    handle: *mut c_void,
    values: Box<Values>,
}

// SAFETY: the handle is used under [`lock`], and the values are behind a lock.
unsafe impl Send for Context {}
// SAFETY: as above.
unsafe impl Sync for Context {}

impl Drop for Context {
    fn drop(&mut self) {
        let _held = lock();
        // SAFETY: the live handle [`Context::make`] was given; the lists that ran it are done ([`crate::dlssfg`]).
        unsafe { (self.library.release)(self.handle) };
    }
}

impl Context {
    /// Made on an open list, which the library may record its first uploads on.
    pub(crate) fn make(
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList,
        size: [u32; 2],
        format: DXGI_FORMAT,
        render: [u32; 2],
    ) -> Result<Context, String> {
        let library = library()?;
        let _held = lock();
        static STARTED: OnceLock<u32> = OnceLock::new();
        let values = Values::new();
        let started = *STARTED.get_or_init(|| {
            let data = wide(&library.folder.to_string_lossy());
            // SAFETY: a terminated path, the live device and our map, all for the call.
            unsafe { (library.init)(0, data.as_ptr(), device.as_raw(), VERSION, values.as_params().cast()) }
        });
        if !succeeded(started) {
            return Err(format!("its library does not start on this card ({started:#x})"));
        }
        for (name, value) in [
            (c"CreationNodeMask", 1),
            (c"VisibilityNodeMask", 1),
            (c"Width", size[0]),
            (c"Height", size[1]),
            (c"DLSSG.BackbufferFormat", format.0 as u32),
            (c"DLSSG.InternalWidth", render[0]),
            (c"DLSSG.InternalHeight", render[1]),
            (c"DLSSG.DynamicResolution", 0),
        ] {
            values.whole(name, value);
        }
        let mut handle = std::ptr::null_mut();
        // SAFETY: an open list, our live map and room for the handle.
        let result = unsafe { (library.create)(list.as_raw(), FEATURE, values.as_params(), &mut handle) };
        if !succeeded(result) || handle.is_null() {
            return Err(format!("its feature is refused ({result:#x})"));
        }
        Ok(Context { library, handle, values })
    }

    /// Records the frame between the one before and `f.picture` on `list`, into the first of `f.outputs`; with no
    /// frame before, or on a reset, `f.picture` itself. The library runs its network when the queue is given `list`
    /// and writes the output behind it: read it, or change its state, in a later list.
    pub(crate) fn generate(&self, list: &ID3D12GraphicsCommandList, f: &crate::mvfg::Frame, camera: &Camera) -> Result<(), String> {
        let v = &self.values;
        for (name, resource) in [
            (c"DLSSG.Backbuffer", Some(f.picture)),
            (c"DLSSG.Depth", Some(f.depth)),
            (c"DLSSG.MVecs", Some(f.vectors)),
            (c"DLSSG.HUDLess", None),
            (c"DLSSG.UI", None),
            (c"DLSSG.OutputInterpolated", f.outputs.first()),
            (c"DLSSG.OutputReal", None),
        ] {
            v.resource(name, resource);
        }
        for (name, matrix) in [
            (c"DLSSG.CameraViewToClip", &camera.to_clip),
            (c"DLSSG.ClipToCameraView", &camera.from_clip),
            (c"DLSSG.ClipToPrevClip", &camera.to_previous),
            (c"DLSSG.PrevClipToClip", &camera.from_previous),
        ] {
            v.set(name, Value::Pointer(matrix.as_ptr() as usize));
        }
        let hdr = crate::fsrfg::hdr(f.format);
        for (name, value) in [
            (c"DLSSG.MultiFrameCount", 1),
            (c"DLSSG.MultiFrameIndex", 1),
            (c"DLSSG.DepthInverted", u32::from(f.depth_inverted)),
            (c"DLSSG.CameraMotionIncluded", 1),
            (c"DLSSG.ColorBuffersHDR", u32::from(hdr)),
            (c"DLSSG.Reset", u32::from(f.reset)),
            (c"DLSSG.NotRenderingGameFrames", 0),
            (c"DLSSG.OrthoProjection", 0),
            (c"DLSSG.BackbufferSubrectBaseX", 0),
            (c"DLSSG.BackbufferSubrectBaseY", 0),
            (c"DLSSG.BackbufferSubrectWidth", f.size[0]),
            (c"DLSSG.BackbufferSubrectHeight", f.size[1]),
            (c"DLSSG.DepthSubrectBaseX", 0),
            (c"DLSSG.DepthSubrectBaseY", 0),
            (c"DLSSG.DepthSubrectWidth", camera.depth[0]),
            (c"DLSSG.DepthSubrectHeight", camera.depth[1]),
            (c"DLSSG.MVecsSubrectBaseX", 0),
            (c"DLSSG.MVecsSubrectBaseY", 0),
            (c"DLSSG.MVecsSubrectWidth", f.render[0]),
            (c"DLSSG.MVecsSubrectHeight", f.render[1]),
        ] {
            v.whole(name, value);
        }
        let [right, up, forward, at] = camera.axes;
        for (name, value) in [
            // To pixels of the vectors' texture, not to a screen's width as Streamline takes them (the test below).
            (c"DLSSG.MvecScaleX", f.vectors_scale[0]),
            (c"DLSSG.MvecScaleY", f.vectors_scale[1]),
            (c"DLSSG.JitterOffsetX", camera.jitter[0]),
            (c"DLSSG.JitterOffsetY", camera.jitter[1]),
            (c"DLSSG.CameraNear", f.planes[0].min(f.planes[1])),
            (c"DLSSG.CameraFar", f.planes[0].max(f.planes[1])),
            (c"DLSSG.CameraFOV", camera.fov),
            (c"DLSSG.CameraAspectRatio", camera.aspect),
            (c"DLSSG.CameraPosX", at[0]),
            (c"DLSSG.CameraPosY", at[1]),
            (c"DLSSG.CameraPosZ", at[2]),
            (c"DLSSG.CameraRightX", right[0]),
            (c"DLSSG.CameraRightY", right[1]),
            (c"DLSSG.CameraRightZ", right[2]),
            (c"DLSSG.CameraUpX", up[0]),
            (c"DLSSG.CameraUpY", up[1]),
            (c"DLSSG.CameraUpZ", up[2]),
            (c"DLSSG.CameraFwdX", forward[0]),
            (c"DLSSG.CameraFwdY", forward[1]),
            (c"DLSSG.CameraFwdZ", forward[2]),
        ] {
            v.real(name, value);
        }
        let _held = lock();
        // SAFETY: an open list, the live handle and map; the frame's resources are in the states NGX asks for (read
        // outside the pixel stage, and unordered access for the output) and kept until the list has run.
        let result = unsafe { (self.library.evaluate)(list.as_raw(), self.handle, v.as_params(), std::ptr::null()) };
        if succeeded(result) { Ok(()) } else { Err(format!("the generation is refused ({result:#x})")) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_answers_each_overload_with_the_value_set() {
        let values = Values::new();
        let map = crate::dlss::Map { params: values.as_params(), layout: crate::dlss::LAYOUTS[0] };
        map.set_u32(c"a", 7);
        map.set_i32(c"b", -3);
        map.set_f32(c"c", 1.5);
        assert_eq!((map.get_u32(c"a"), map.get_i32(c"a"), map.get_i32(c"b")), (Some(7), Some(7), Some(-3)));
        assert_eq!(values.held.lock().unwrap()[b"c".as_slice()], Value::Real(1.5));
        assert_eq!(map.get_u32(c"none"), None);
    }

    /// With the library's folder in `LARP_ANR_PATH` only: a picture between two of a moving one.
    #[test]
    fn the_frame_between_two_is_half_way() {
        if std::env::var_os("LARP_ANR_PATH").is_none() || !installed() {
            return;
        }
        let one = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let mut camera = Camera {
            to_clip: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.7778, 0.0, 0.0], [0.0, 0.0, 0.00002, -1.0], [0.0, 0.0, 0.1, 0.0]],
            from_clip: [[1.0, 0.0, 0.0, 0.0], [0.0, 0.5625, 0.0, 0.0], [0.0, 0.0, 0.0, 10.0], [0.0, 0.0, -1.0, 0.0002]],
            to_previous: one,
            from_previous: one,
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0], [0.0; 3]],
            fov: 1.0247,
            aspect: 1.7778,
            jitter: [0.0; 2],
            depth: [0; 2],
        };
        for (coarse, axis) in [(1, 0), (2, 0), (2, 1)] {
            let mut context = None;
            crate::mvfg::tests::half_way(12, coarse, axis, |device, list, frame| {
                let context: &mut Option<Context> = &mut context;
                if context.is_none() {
                    *context = Some(Context::make(device, list, frame.size, frame.format, frame.render)?);
                }
                camera.depth = frame.render;
                context.as_ref().unwrap().generate(list, frame, &camera)
            });
        }
    }
}
