//! AURA: the pause screen's page of the two leads, lit without the title's rays.
//!
//! The title draws the two before a plain backdrop with its usual deferred lighting: their surfaces, then
//! one full-screen draw for each kind of material that adds up the lights and the indirect light. On that
//! page it runs neither the program that puts the rays' indirect light together nor the one that measures
//! the exposure. Without rays there is nothing in the indirect light, and no light of the page reaches the
//! two: they were black cut-outs (GTX cards).
//!
//! Here those draws, on that page alone, read a texture of ours in place of the indirect light: a studio's
//! light by the direction each surface faces (a key light from the upper left of the camera, a weaker one
//! from the right, some from all around), as strong as the backdrop asks for. The page is told by the two
//! programs missing for [`PAGE`] frames in a row; in a street or a room both run in each frame, so nothing
//! is touched there. The light comes up over [`RISE`] frames.
//!
//! `LARP_STUDIO_LIGHTS=<multiple>` of that light (unset: 1; `0`: off). Off as well while the title's rays run.
//! Each visit to the page says in the log what the title had there and what came of it.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{Interface, s};

use crate::ambient::Role;
use crate::host::HostList;
use crate::program_text::Text;

/// The starts of the names of the programs that light one kind of material ([`crate::program_text`]): those
/// for tiles without the sun, and with it. All 240 of the title's read the views below at these places of
/// their tables.
const LIGHTS: [Text; 2] = [Text::new(25, 0x8462_F55F_6DBC_CD19), Text::new(19, 0x2F6F_9650_D804_6500)];

pub(crate) fn part(stage: &str, container: &[u8]) -> bool {
    stage == "pixel" && LIGHTS.iter().any(|t| t.is_in(container))
}

/// Where those programs read the indirect diffuse light and the surfaces' normals: the table, the dword.
pub(crate) const INDIRECT: (u8, u32) = (0, 1008);
pub(crate) const NORMALS: (u8, u32) = (0, 1168);
/// [`INDIRECT`] as the table and the entry, and the shape of the view there (a 2D texture of floats).
pub(crate) const ENTRY: (u8, u32) = (INDIRECT.0, INDIRECT.1 / 8);
pub(crate) const SHAPE: u8 = 2;
/// And one over the pre-exposure with the pre-exposure (in the same table).
pub(crate) const EXPOSED: u32 = 168;

/// Frames in a row without the two programs before it is that page, and those the light comes up over.
const PAGE: u32 = 4;
const RISE: u32 = 20;

/// Frames begun since either of the two last ran. The program that begins one here runs in every frame,
/// that page's too.
static QUIET: AtomicU32 = AtomicU32::new(0);

pub(crate) fn note_role(role: Role) {
    match role {
        Role::Radiance => {
            QUIET.fetch_add(1, Relaxed);
        }
        Role::Resolve => QUIET.store(0, Relaxed),
        _ => {}
    }
}

/// Whether the exposure's draw is to be looked for: never while the other program runs in each frame.
#[inline(always)]
pub(crate) fn waiting() -> bool {
    QUIET.load(Relaxed) >= 2
}

pub(crate) fn note_exposure() {
    QUIET.store(0, Relaxed);
}

/// The frames that page has been shown; `None` anywhere else, and while this is off.
#[inline(always)]
pub(crate) fn page() -> Option<u32> {
    let frames = shown(QUIET.load(Relaxed))?;
    (level() > 0.0 && !crate::rt::rays_found()).then_some(frames)
}

#[inline(always)]
fn shown(quiet: u32) -> Option<u32> {
    quiet.checked_sub(PAGE)
}

fn rise(frames: u32) -> f32 {
    ((frames + 1) as f32 / RISE as f32).min(1.0)
}

fn level() -> f32 {
    static LEVEL: OnceLock<f32> = OnceLock::new();
    *LEVEL.get_or_init(|| parse(std::env::var("LARP_STUDIO_LIGHTS").ok().as_deref()))
}

fn parse(value: Option<&str>) -> f32 {
    value.and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite()).map_or(1.0, |v| v.clamp(0.0, 8.0))
}

/// What the pass is made from: the normals, the light the title has there (if it can be read), the two
/// numbers of [`EXPOSED`] on the card, the camera (rows right, up, back, position).
pub(crate) struct Given<'a> {
    pub(crate) normals: &'a ID3D12Resource,
    pub(crate) title: Option<&'a ID3D12Resource>,
    pub(crate) exposed: Option<u64>,
    pub(crate) camera: Option<[[f32; 4]; 4]>,
}

/// The format of our light, and a normal's as it is read (its three bytes are no colour).
pub(crate) const FORMAT: DXGI_FORMAT = DXGI_FORMAT_R16G16B16A16_FLOAT;

/// Whether our passes can read `d` as the title's normals.
pub(crate) fn normals_fit(d: &D3D12_RESOURCE_DESC) -> bool {
    flat(d) && matches!(d.Format, DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM)
}

/// Whether they can read `d` as the title's light.
pub(crate) fn light_fits(d: &D3D12_RESOURCE_DESC) -> bool {
    flat(d) && matches!(d.Format, DXGI_FORMAT_R11G11B10_FLOAT | DXGI_FORMAT_R16G16B16A16_FLOAT | DXGI_FORMAT_R32G32B32A32_FLOAT | DXGI_FORMAT_R9G9B9E5_SHAREDEXP)
}

fn flat(d: &D3D12_RESOURCE_DESC) -> bool {
    d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && d.DepthOrArraySize == 1 && d.SampleDesc.Count == 1 && d.Width <= 16384
}

/// A visit to the page: what was done in it last, and what is to be said.
struct Visit {
    frames: u32,
    /// The lists and the normals our texture was made in and from, in the frame `frames`, and the list's
    /// count of texture writes then.
    made: Vec<(u64, usize, u64)>,
    /// Draws given our light.
    draws: u32,
    said: bool,
    /// The frame the numbers were copied in to be read here.
    looked: Option<u32>,
}

static VISIT: Mutex<Visit> = Mutex::new(Visit { frames: u32::MAX, made: Vec::new(), draws: 0, said: false, looked: None });
/// The frame of a visit whose numbers are copied, and the frames after which the card is done with it.
const LOOK_AT: u32 = 30;
const DONE_AFTER: u32 = 16;

fn visit() -> std::sync::MutexGuard<'static, Visit> {
    VISIT.lock().unwrap_or_else(|e| e.into_inner())
}

/// The visit at its frame `frames`: another one where the count went back.
fn step(v: &mut Visit, frames: u32) {
    if frames < v.frames {
        *v = Visit { frames, made: Vec::new(), draws: 0, said: false, looked: None };
    } else if frames > v.frames {
        v.frames = frames;
        v.made.clear();
    }
}

/// Our one texture is made for `key`: what it held of other normals is gone, in every list.
fn fill(v: &mut Visit, key: (u64, usize, u64)) {
    v.made.retain(|k| k.1 == key.1);
    v.made.push(key);
}

/// Once a visit: what the title had there, and what is done or why not.
pub(crate) fn say(frames: u32, text: impl FnOnce() -> String) {
    let mut v = visit();
    step(&mut v, frames);
    if !std::mem::replace(&mut v.said, true) {
        tracing::info!("the leads' page: {}", text());
    }
}

/// A draw was given our light.
pub(crate) fn note_draw() {
    visit().draws += 1;
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=16, b0), DescriptorTable(SRV(t0, numDescriptors=2), UAV(u0)), SRV(t2), UAV(u1), UAV(u2)"
cbuffer Set : register(b0) {
    // The camera's axes in the world; how strong the light is, whether `exposed` is there.
    float3 right; float strength;
    float3 up; uint has_exposed;
    float3 back; uint pad;
    uint2 size; uint2 pads;
};
Texture2D<float4> normals : register(t0);
Texture2D<float4> title : register(t1);
ByteAddressBuffer exposed : register(t2);
RWTexture2D<float4> light : register(u0);
// The picture in cells (`crate::ambient`), in the unit of the indirect light.
RWStructuredBuffer<float4> cells : register(u1);
// The backdrop's light and its luminance; the title's own light, and how far the surfaces face the camera;
// the two numbers, the picture's mean, ours; the part of the picture that is black.
RWStructuredBuffer<float4> said : register(u2);
#define CX 64
#define CY 36
static const float3 LUMA = float3(0.2126, 0.7152, 0.0722);

float3 sound(float3 c) { return any((asuint(c) & 0x7f800000u) == 0x7f800000u) ? 0.0 : max(c, 0.0); }

// As the title packs it: an octahedron's two numbers of 12 bits.
float3 normal_at(uint2 p) {
    uint3 b = uint3(normals.Load(int3(p, 0)).gba * 255.0 + 0.5);
    uint bits = b.x | b.y << 8 | b.z << 16;
    float2 o = float2(bits & 0xfffu, bits >> 12) * (2.0 / 4095.0) - 1.0;
    float z = 1.0 - abs(o.x) - abs(o.y);
    float t = saturate(-z);
    o += float2(o.x >= 0.0 ? -t : t, o.y >= 0.0 ? -t : t);
    return normalize(float3(o, z));
}

float from(float3 n, float3 way) { return saturate(dot(n, normalize(way)) * 0.8 + 0.2); }

// A surface that sends back a third and faces the camera comes out about twice the backdrop.
float3 studio(float3 n) {
    float4 behind = said[0];
    if (behind.a <= 0.0) return 0.0;
    float3 tint = lerp(1.0, min(behind.rgb / behind.a, 3.0), 0.35);
    float key = from(n, -0.35 * right + 0.5 * up + 0.9 * back);
    float fill = from(n, 0.7 * right + 0.2 * up + 0.6 * back);
    return min(strength * behind.a * (4.0 * key + (1.8 + 2.0 * fill) * tint), 60000.0);
}

float3 zone(uint2 a, uint2 b) {
    float3 sum = 0.0;
    for (uint y = a.y; y < b.y; y++) for (uint x = a.x; x < b.x; x++) sum += sound(cells[y * CX + x].rgb);
    return sum / float((b.x - a.x) * (b.y - a.y));
}

[RootSignature(RS)]
[numthreads(1, 1, 1)]
void measure() {
    // The backdrop at the picture's edges: the darkest of four places, so that a lead lit up before one or
    // two of them does not light itself. (Before all four it could, up to the bound the cells have.)
    float3 at[4] = { zone(uint2(0, 0), uint2(8, 10)), zone(uint2(56, 0), uint2(64, 10)), zone(uint2(0, 10), uint2(4, 26)), zone(uint2(60, 10), uint2(64, 26)) };
    float4 behind = 0.0;
    for (uint i = 0; i < 4; i++) {
        float l = dot(at[i], LUMA);
        if (l > 0.0 && (behind.a <= 0.0 || l < behind.a)) behind = float4(at[i], l);
    }
    said[0] = behind;
    float3 theirs = 0.0;
    float facing = 0.0, ours = 0.0, mean = 0.0, black = 0.0;
    uint w, h;
    title.GetDimensions(w, h);
    for (uint y = 0; y < 9; y++) for (uint x = 0; x < 16; x++) {
        float2 place = (float2(x, y) + 0.5) / float2(16.0, 9.0);
        float3 n = normal_at(uint2(place * float2(size)));
        facing += dot(n, back) / 144.0;
        ours += dot(studio(n), LUMA) / 144.0;
        theirs += sound(title.Load(int3(place * float2(w, h), 0)).rgb) / 144.0;
    }
    for (uint c = 0; c < CX * CY; c++) {
        float l = dot(sound(cells[c].rgb), LUMA);
        mean += l / float(CX * CY);
        black += l < 0.05 * behind.a ? 1.0 / float(CX * CY) : 0.0;
    }
    said[1] = float4(theirs, facing);
    said[2] = float4(has_exposed != 0u ? asfloat(exposed.Load2(0)) : 0.0, mean, ours);
    said[3] = float4(black, 0.0, 0.0, 0.0);
}

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void shine(uint3 id : SV_DispatchThreadID) {
    if (all(id.xy < size)) light[id.xy] = float4(studio(normal_at(id.xy)), 1.0);
}
"#;

const WORDS: usize = 16;
type Said = [[f32; 4]; 4];
const SAID_BYTES: u64 = size_of::<Said>() as u64;
/// The views a recording of the pass reads and writes by.
const VIEWS: u32 = 3;

struct Pass {
    step: u32,
    root: ID3D12RootSignature,
    measure: ID3D12PipelineState,
    shine: ID3D12PipelineState,
    said: ID3D12Resource,
    back: ID3D12Resource,
    read: *const Said,
    /// Our light, always readable by shaders but for the pass itself.
    light: Mutex<Option<ID3D12Resource>>,
}
// SAFETY: D3D12 objects are free-threaded; the mapping lives as long as its buffer and is only read.
unsafe impl Send for Pass {}
// SAFETY: as above.
unsafe impl Sync for Pass {}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let host = crate::host::host()?;
        let said = host.uav_buffer(crate::hostmem::Pool::Diagnostics, SAID_BYTES)?;
        let back = host.read_back_buffer(crate::hostmem::Pool::Diagnostics, SAID_BYTES)?;
        Pass::new(&host.device, said, back).inspect_err(|e| tracing::warn!(error = %e, "no light for the leads' page")).ok()
    })
    .as_ref()
}

impl Pass {
    fn new(device: &ID3D12Device, said: ID3D12Resource, back: ID3D12Resource) -> windows::core::Result<Pass> {
        let measure = crate::host::compile(SOURCE, s!("measure"), s!("cs_5_1"))?;
        let shine = crate::host::compile(SOURCE, s!("shine"), s!("cs_5_1"))?;
        // SAFETY: plain creations from the live code; a read-back buffer may stay mapped.
        unsafe {
            let root: ID3D12RootSignature = device.CreateRootSignature(0, &measure)?;
            let pipeline = |code: &[u8]| {
                device.CreateComputePipelineState::<ID3D12PipelineState>(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                })
            };
            let (measure, shine) = (pipeline(&measure)?, pipeline(&shine)?);
            let mut read = std::ptr::null_mut();
            back.Map(0, None, Some(&mut read))?;
            Ok(Pass {
                step: device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV),
                root,
                measure,
                shine,
                said,
                back,
                read: read.cast(),
                light: Mutex::new(None),
            })
        }
    }

    /// Our texture of that size. (shortcut: one for all views of the page, made again where they differ in
    /// size; two if a page shows two at once.)
    fn light(&self, device: &ID3D12Device, width: u64, height: u32) -> windows::core::Result<ID3D12Resource> {
        let mut held = self.light.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = held.as_ref() {
            // SAFETY: a plain query on a live resource.
            let d = unsafe { t.GetDesc() };
            if (d.Width, d.Height) == (width, height) {
                return Ok(t.clone());
            }
        }
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: width,
            Height: height,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a texture.
        unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, RESTS, None, &mut made)? };
        let made = made.ok_or_else(windows::core::Error::empty)?;
        crate::hostmem::committed(crate::hostmem::Pool::Textures, &heap, &made);
        Ok(held.insert(made).clone())
    }

    /// Room for one recording's views: its list keeps it until the card is done, so no other writes there.
    fn views(device: &ID3D12Device) -> windows::core::Result<ID3D12DescriptorHeap> {
        // SAFETY: a plain creation.
        unsafe {
            device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: VIEWS,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            })
        }
    }

    /// Records the two passes; `between` puts what the first wrote in order for the second.
    ///
    /// # Safety
    /// An open list; live resources of the kinds asked for, `light` open to unordered access and the others
    /// to be read by compute shaders; `views` new and kept until the list has run; `cells` names the picture's cells, `exposed` 8 bytes, if there.
    #[allow(clippy::too_many_arguments)]
    unsafe fn record(&self, device: &ID3D12Device, l: &ID3D12GraphicsCommandList, views: &ID3D12DescriptorHeap, given: &Given, light: &ID3D12Resource, cells: u64, strength: f32, between: impl Fn()) {
        // SAFETY: a plain query on a live resource.
        let d = unsafe { given.normals.GetDesc() };
        let size = [d.Width as u32, d.Height];
        let words = words(given.camera, strength, given.exposed.is_some(), size);
        // SAFETY: a plain query on a live heap.
        let first = unsafe { views.GetCPUDescriptorHandleForHeapStart() };
        let cpu = |at: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: first.ptr + (at * self.step) as usize };
        let read = |format| D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: format,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
        };
        // SAFETY: the caller's; slots of our heap; live objects of ours. (A null view reads zeros.)
        unsafe {
            let theirs = given.title.map_or(FORMAT, |t| t.GetDesc().Format);
            device.CreateShaderResourceView(given.normals, Some(&read(DXGI_FORMAT_R8G8B8A8_UNORM)), cpu(0));
            device.CreateShaderResourceView(given.title, Some(&read(theirs)), cpu(1));
            device.CreateUnorderedAccessView(light, None::<&ID3D12Resource>, None, cpu(2));
            for (at, r) in [Some(given.normals), given.title, Some(light)].into_iter().enumerate() {
                crate::shows::wrote(cpu(at as u32), r, "as a view of the leads' page's light");
            }
            l.SetDescriptorHeaps(&[Some(views.clone())]);
            l.SetComputeRootSignature(&self.root);
            l.SetComputeRoot32BitConstants(0, WORDS as u32, words.as_ptr().cast(), 0);
            l.SetComputeRootDescriptorTable(1, views.GetGPUDescriptorHandleForHeapStart());
            // (Not read where it is not there; some buffer all the same.)
            l.SetComputeRootShaderResourceView(2, given.exposed.unwrap_or(cells));
            l.SetComputeRootUnorderedAccessView(3, cells);
            l.SetComputeRootUnorderedAccessView(4, self.said.GetGPUVirtualAddress());
            l.SetPipelineState(&self.measure);
            l.Dispatch(1, 1, 1);
            between();
            l.SetPipelineState(&self.shine);
            l.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
        }
    }
}

/// How our light rests: what `LAYOUT_SHADER_RESOURCE` is in the older terms.
const RESTS: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_ALL_SHADER_RESOURCE;

/// The constants as the shaders read them. Without a camera the light comes from above.
fn words(camera: Option<[[f32; 4]; 4]>, strength: f32, exposed: bool, size: [u32; 2]) -> [u32; WORDS] {
    let m = camera.filter(|m| m.iter().flatten().all(|v| v.is_finite())).unwrap_or([[0.0; 4], [0.0, 0.0, 1.0, 0.0], [0.0; 4], [0.0; 4]]);
    let row = |k: usize, w: u32| [m[k][0].to_bits(), m[k][1].to_bits(), m[k][2].to_bits(), w];
    let mut words = [0; WORDS];
    let rows = [row(0, strength.to_bits()), row(1, exposed.into()), row(2, 0), [size[0], size[1], 0, 0]];
    words.iter_mut().zip(rows.into_iter().flatten()).for_each(|(to, v)| *to = v);
    words
}

/// Our light for a draw in `list` on the page's frame `frames`, and whether a pass was recorded for it now
/// (which leaves the list with state of its own). One a frame, list and image of normals
/// as it stands.
pub(crate) fn light(list: &HostList, frames: u32, given: &Given) -> Result<(ID3D12Resource, bool), &'static str> {
    let host = crate::host::host().ok_or("no card")?;
    let pass = pass().ok_or("our pass could not be made")?;
    let (cells, ..) = crate::ambient::around().ok_or("the picture is not measured (the indirect light's stand-in is off)")?;
    // SAFETY: a plain query on a live resource.
    let d = unsafe { given.normals.GetDesc() };
    let mut v = visit();
    step(&mut v, frames);
    if let Some(at) = v.looked.filter(|at| frames >= at + DONE_AFTER) {
        v.looked = None;
        // SAFETY: mapped as long as the pass lives; the card wrote it frames ago.
        let [behind, theirs, [one_over, pre, mean, ours], [black, ..]] = unsafe { pass.read.read_volatile() };
        tracing::info!(
            "the leads' page, frame {at}: backdrop {:.4} {:.4} {:.4} | the title's indirect light {:.5} {:.5} {:.5}, ours {ours:.4} | one over the pre-exposure {one_over:.6}, pre-exposure {pre:.6} | \
             the picture's mean {mean:.4}, {:.0}% of it black | surfaces face the camera by {:+.2} | {} draws lit so far",
            behind[0], behind[1], behind[2], theirs[0], theirs[1], theirs[2], black * 100.0, theirs[3], v.draws
        );
    }
    // (Under the visit's lock, as the texture may be made again; and anew where the list wrote a texture since.)
    let light = pass.light(&host.device, d.Width, d.Height).map_err(|_| "no memory for our light")?;
    let key = (list.id(), given.normals.as_raw() as usize, list.texture_writes());
    if v.made.contains(&key) {
        return Ok((light, false));
    }
    let views = Pass::views(&host.device).map_err(|_| "no room for our views")?;
    fill(&mut v, key);
    let look = frames == LOOK_AT;
    if look {
        v.looked = Some(frames);
    }
    drop(v);
    list.keep(&views);
    list.keep(&light);
    list.keep(cells);
    list.keep(given.normals);
    if let Some(title) = given.title {
        list.keep(title);
    }
    crate::cardzones::own(list, "layer: the leads' page's light");
    list.note_gpu_work();
    crate::barriers::everything(list);
    let [open, close] = crate::barriers::srv_to_uav_around(&light);
    let l = &list.list;
    // SAFETY: an open list; the title's draw is about to read the normals and its light, so they are in a
    // layout shaders read (the caller made them ready); ours is opened here; the cells are the stand-in's.
    unsafe {
        crate::barriers::record_textures(l, &[open]);
        pass.record(&host.device, l, &views, given, &light, cells.GetGPUVirtualAddress(), level() * rise(frames), || crate::barriers::everything(list));
        crate::barriers::record_textures(l, &[close]);
        crate::barriers::everything(list);
        if look {
            l.CopyBufferRegion(&pass.back, 0, &pass.said, 0, SAID_BYTES);
        }
    }
    Ok((light, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_told_by_what_is_missing_and_left_at_once() {
        // (The one test that moves the count.)
        let mut most = 0;
        for _ in 0..50 {
            // A street or a room: both programs in each frame.
            note_role(Role::Radiance);
            assert!(!waiting() && shown(QUIET.load(Relaxed)).is_none());
            note_role(Role::Air);
            note_role(Role::Resolve);
        }
        for _ in 0..PAGE + 9 {
            note_role(Role::Radiance);
            most = most.max(shown(QUIET.load(Relaxed)).map_or(0, |f| f + 1));
        }
        assert_eq!(most, 10);
        assert!(waiting());
        note_exposure();
        assert!(shown(QUIET.load(Relaxed)).is_none());
        for _ in 0..PAGE {
            note_role(Role::Radiance);
        }
        assert_eq!(shown(QUIET.load(Relaxed)), Some(0));
        note_role(Role::Resolve);
        assert!(shown(QUIET.load(Relaxed)).is_none());
    }

    #[test]
    fn the_light_comes_up_and_the_switch_is_a_multiple() {
        assert!(rise(0) <= 0.05 && rise(RISE - 1) == 1.0 && rise(1000) == 1.0);
        assert_eq!([None, Some("0"), Some(" 1.5 "), Some("x"), Some("NaN"), Some("-3"), Some("99")].map(parse), [1.0, 0.0, 1.5, 1.0, 1.0, 0.0, 8.0]);
    }

    #[test]
    fn a_visit_begins_where_the_count_goes_back() {
        let mut v = Visit { frames: u32::MAX, made: Vec::new(), draws: 0, said: false, looked: None };
        step(&mut v, 0);
        (v.said, v.made, v.draws) = (true, vec![(1, 2, 0)], 3);
        step(&mut v, 0);
        assert!(v.said && v.made == [(1, 2, 0)]);
        step(&mut v, 1);
        assert!(v.said && v.made.is_empty() && v.draws == 3);
        // Two lists of the same normals keep theirs; other normals take the texture from both.
        fill(&mut v, (1, 7, 0));
        fill(&mut v, (2, 7, 0));
        assert_eq!(v.made, [(1, 7, 0), (2, 7, 0)]);
        fill(&mut v, (1, 8, 0));
        assert_eq!(v.made, [(1, 8, 0)]);
        step(&mut v, 0);
        assert!(!v.said && v.draws == 0);
    }

    /// The title's programs in the folder `LARP_STUDIO_PROGRAMS` (never in the repository): each is told by
    /// its name, and where it reads the indirect light out of the lists, the view has the shape of ours.
    #[test]
    fn each_program_reads_the_light_where_ours_goes() {
        let Some(folder) = std::env::var_os("LARP_STUDIO_PROGRAMS") else { return };
        let (mut all, mut out_of_lists) = (0, 0);
        for f in std::fs::read_dir(folder).unwrap() {
            let c = std::fs::read(f.unwrap().path()).unwrap();
            assert!(part("pixel", &c));
            let host = larp_shader::emit::translate(&c).unwrap();
            all += 1;
            for &(_, slot, entry, shape) in &host.promoted_table_srvs {
                if (slot, entry) == ENTRY {
                    assert_eq!(shape, SHAPE);
                    out_of_lists += 1;
                }
            }
            assert_eq!(out_of_lists, all, "one of them reads the light elsewhere");
        }
        assert!(all > 0);
        println!("{all} programs, {out_of_lists} read the light out of the lists");
    }

    /// The title's packing of a normal, the other way about.
    fn packed(n: [f32; 3]) -> [u8; 4] {
        let sum = n.iter().map(|v| v.abs()).sum::<f32>();
        let [x, y, z] = n.map(|v| v / sum);
        let (x, y) = if z < 0.0 { ((1.0 - y.abs()) * x.signum(), (1.0 - x.abs()) * y.signum()) } else { (x, y) };
        let bits = |v: f32| ((v + 1.0) * 0.5 * 4095.0).round() as u32;
        let all = bits(x) | bits(y) << 12;
        [77, all as u8, (all >> 8) as u8, (all >> 16) as u8]
    }

    fn half(h: u16) -> f32 {
        let (e, m) = (i32::from(h >> 10 & 31), f32::from(h & 1023) / 1024.0);
        (if e == 0 { m * 2f32.powi(-14) } else { (1.0 + m) * 2f32.powi(e - 15) }) * if h >> 15 == 1 { -1.0 } else { 1.0 }
    }

    /// On the card: what faces the camera is lit several times what faces away, by the backdrop's own light
    /// whatever is before one edge of it, and nothing is lit at no strength.
    #[test]
    fn the_leads_are_lit_by_the_way_they_face_on_a_card() {
        use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
        const SIDE: usize = 64;
        const CELLS: usize = 64 * 36;
        type Normals = [[[u8; 4]; SIDE]; SIDE];
        type Cells = [[f32; 4]; CELLS];
        type Out = [[[u16; 4]; SIDE]; SIDE];
        const NORMALS_BYTES: u64 = size_of::<Normals>() as u64;
        const CELLS_BYTES: u64 = size_of::<Cells>() as u64;
        const OUT_BYTES: u64 = size_of::<Out>() as u64;
        // The camera looks along +y; z is up.
        let camera = [[1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, -1.0, 0.0, 0.0], [9.0, 9.0, 9.0, 1.0]];
        let ways = [[0.0, -1.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [-0.6, -0.64, 0.48]];
        let normals: Normals = std::array::from_fn(|y| std::array::from_fn(|x| packed(ways[y / 32 * 2 + x / 32])));
        let cells: Vec<[f32; 4]> = (0..CELLS)
            .map(|c| match (c % 64, c / 64) {
                (0..8, 0..10) => [5.0, 5.0, 5.0, 1.0],
                (20..44, 6..) => [0.0, 0.0, 0.0, 1.0],
                _ => [0.12, 0.08, 0.14, 1.0],
            })
            .collect();
        let behind = 0.2126 * 0.12 + 0.7152 * 0.08 + 0.0722 * 0.14;
        // SAFETY: plain creations and submissions waited for, on a device of the test's own; everything a list
        // names lives until its submission is done.
        let (lit, dark, said) = unsafe {
            let mut device: Option<ID3D12Device> = None;
            if D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device).is_err() {
                return;
            }
            let device = device.unwrap();
            let make = |kind, desc: D3D12_RESOURCE_DESC, state| {
                let mut made: Option<ID3D12Resource> = None;
                let heap = D3D12_HEAP_PROPERTIES { Type: kind, ..Default::default() };
                device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, state, None, &mut made).unwrap();
                made.unwrap()
            };
            let one = DXGI_SAMPLE_DESC { Count: 1, Quality: 0 };
            let buffer = |kind, bytes, state, flags| {
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                    Width: bytes,
                    Height: 1,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    SampleDesc: one,
                    Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    Flags: flags,
                    ..Default::default()
                };
                make(kind, desc, state)
            };
            let texture = |format, flags, state| {
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                    Width: SIDE as u64,
                    Height: SIDE as u32,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: format,
                    SampleDesc: one,
                    Flags: flags,
                    ..Default::default()
                };
                make(D3D12_HEAP_TYPE_DEFAULT, desc, state)
            };
            let (up, down) = (D3D12_HEAP_TYPE_UPLOAD, D3D12_HEAP_TYPE_READBACK);
            let (none, uav) = (D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
            let (dest, open) = (D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
            let from = buffer(up, NORMALS_BYTES + CELLS_BYTES + 8, D3D12_RESOURCE_STATE_GENERIC_READ, none);
            let mut at = std::ptr::null_mut();
            from.Map(0, None, Some(&mut at)).unwrap();
            let at = at.cast::<u8>();
            at.cast::<Normals>().write_unaligned(normals);
            std::ptr::copy_nonoverlapping(cells.as_ptr().cast::<u8>(), at.add(NORMALS_BYTES as usize), CELLS_BYTES as usize);
            at.add((NORMALS_BYTES + CELLS_BYTES) as usize).cast::<[f32; 2]>().write_unaligned([4.0, 0.25]);
            let image = texture(DXGI_FORMAT_R8G8B8A8_TYPELESS, none, dest);
            let card = buffer(D3D12_HEAP_TYPE_DEFAULT, CELLS_BYTES, dest, uav);
            let light = texture(FORMAT, uav, open);
            let out = buffer(down, OUT_BYTES, dest, none);
            let said = buffer(D3D12_HEAP_TYPE_DEFAULT, SAID_BYTES, open, uav);
            let said_back = buffer(down, SAID_BYTES, dest, none);
            let pass = Pass::new(&device, said.clone(), said_back.clone()).expect("the pass");
            let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).unwrap();
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let moved = |list: &ID3D12GraphicsCommandList, r: &ID3D12Resource, before, after| {
                list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER {
                    Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
                    Anonymous: D3D12_RESOURCE_BARRIER_0 {
                        Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                            pResource: std::mem::transmute_copy(r),
                            Subresource: 0,
                            StateBefore: before,
                            StateAfter: after,
                        }),
                    },
                    ..Default::default()
                }]);
            };
            let place = |r: &ID3D12Resource, format, pitch| D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(r),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: format, Width: SIDE as u32, Height: SIDE as u32, Depth: 1, RowPitch: pitch },
                    },
                },
            };
            let whole = |r: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(r),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let mut runs = Vec::new();
            for (n, strength) in [1.0f32, 0.0].into_iter().enumerate() {
                let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).unwrap();
                let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, kind, &allocator, None).unwrap();
                if n == 0 {
                    list.CopyTextureRegion(&whole(&image), 0, 0, 0, &place(&from, DXGI_FORMAT_R8G8B8A8_TYPELESS, 256), None);
                    list.CopyBufferRegion(&card, 0, &from, NORMALS_BYTES, CELLS_BYTES);
                    moved(&list, &image, dest, RESTS);
                    moved(&list, &card, dest, open);
                }
                let given = Given { normals: &image, title: None, exposed: Some(from.GetGPUVirtualAddress() + NORMALS_BYTES + CELLS_BYTES), camera: Some(camera) };
                let views = Pass::views(&device).unwrap();
                pass.record(&device, &list, &views, &given, &light, card.GetGPUVirtualAddress(), strength, || {
                    list.ResourceBarrier(&[D3D12_RESOURCE_BARRIER { Type: D3D12_RESOURCE_BARRIER_TYPE_UAV, ..Default::default() }]);
                });
                moved(&list, &light, open, D3D12_RESOURCE_STATE_COPY_SOURCE);
                moved(&list, &said, open, D3D12_RESOURCE_STATE_COPY_SOURCE);
                list.CopyTextureRegion(&place(&out, FORMAT, 512), 0, 0, 0, &whole(&light), None);
                list.CopyBufferRegion(&said_back, 0, &said, 0, SAID_BYTES);
                moved(&list, &light, D3D12_RESOURCE_STATE_COPY_SOURCE, open);
                moved(&list, &said, D3D12_RESOURCE_STATE_COPY_SOURCE, open);
                list.Close().unwrap();
                queue.ExecuteCommandLists(&[Some(list.cast().unwrap())]);
                queue.Signal(&fence, n as u64 + 1).unwrap();
                // (No event: this waits.)
                fence.SetEventOnCompletion(n as u64 + 1, Default::default()).unwrap();
                let mut at = std::ptr::null_mut();
                out.Map(0, None, Some(&mut at)).unwrap();
                runs.push((at.cast::<Out>().read_unaligned(), pass.read.read_volatile()));
                out.Unmap(0, None);
            }
            (runs[0].0, runs[1].0, runs[0].1)
        };
        let luma = |out: &Out, way: usize| {
            let [r, g, b, _] = out[way / 2 * 32 + 16][way % 2 * 32 + 16].map(half);
            (0.2126 * r + 0.7152 * g + 0.0722 * b) / behind
        };
        let [facing, away, right, corner] = [0, 1, 2, 3].map(|way| luma(&lit, way));
        assert!((6.0..7.3).contains(&facing), "{facing}");
        assert!((1.7..1.9).contains(&away), "{away}");
        assert!((2.5..4.5).contains(&right), "{right}");
        assert!(corner > facing * 0.9, "{corner}");
        assert_eq!([0, 1, 2, 3].map(|way| luma(&dark, way)), [0.0; 4]);
        assert!((said[0][3] - behind).abs() < 1e-4, "the darkest edge: {said:?}");
        assert_eq!(said[1][..3], [0.0; 3]);
        assert_eq!(said[2][..2], [4.0, 0.25]);
        assert!((said[3][0] - 24.0 * 30.0 / CELLS as f32).abs() < 1e-3, "{said:?}");
    }
}
