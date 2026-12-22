// AURA: ported from Darner (TrustNo1, git.gtahub.st/TrustNo1/Darner, GPL-3.0-or-later),
// adapted to the AURA engine (vodka base) and its software ray tracing (`LARP_SOFT_RT`).
//! The draws' and dispatches' share of the stand-ins for traced light (Darner's F1 Lighting
//! rows, `crate::ambient` and `crate::mirror`): which title program a dispatch or draw is,
//! the views of its tables the stand-in's passes read and write, and the reflections' miss
//! program left out when the title's rays find nothing.
//!
//! As Darner's `draw.rs` has them, with what this base does otherwise:
//! - the views are found by the program's tables only (`t.used`): a pass of ours reads only
//!   what the title's program just used, so every texture is in a layout the title's own
//!   barriers made for that use (`crate::barriers`: the layer changes no title texture's
//!   layout). Darner's last look for the picture's depth, at places of the frame's table the
//!   miss program does not read, is not taken: nothing says that texture is readable there;
//! - a mirror's light is added only where the list's own record says the lit image is a
//!   render target and the colour readable by shaders, or where it cannot tell
//!   (`HostList::layout_now` knows textures of one subresource).

use std::sync::atomic::{AtomicU64, Ordering};

use larp_shader::{ResourceType, RootType};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;

use super::{Root, State};
use crate::ambient::{AIR, ALPHA, DEPTH, LIGHT, MISS_DEPTH, MISS_LIGHT, MissNote, RADIANCE, Role, Views};
use crate::descriptor::View;
use crate::host::HostList;
use crate::object::This;
use crate::pipeline::host::HostPipeline;

macro_rules! once {
    ($($arg:tt)*) => {{
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::info!($($arg)*));
    }};
}

/// Whether the reflections' miss program for opaque surfaces is left out: `keep` is
/// `LARP_RAYMISS_KEEP` (`1` runs it always, `0` never); unset, it is left out while the
/// title's rays find nothing, unless the reflection stand-in follows it (`estimated`).
fn miss_left_out(keep: Option<bool>, rays_found: bool, estimated: impl FnOnce() -> bool) -> bool {
    match keep {
        Some(keep) => !keep,
        None => !rays_found && !estimated(),
    }
}

/// Whether the programs that shade ray hits are left out ([`State::ray_hits_left_out`]).
fn hits_left_out(keep: bool, rays_found: bool) -> bool {
    !keep && !rays_found
}

/// `LARP_RAYMISS_ESTIMATED=1` (off by default): the miss program runs with ray tracing off
/// too, while the reflection stand-in follows it.
fn miss_estimated_asked() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_RAYMISS_ESTIMATED").is_ok_and(|v| v.trim() == "1"))
}

/// Mirror lights recorded and held back because a texture was in another layout.
static MIRROR_HELD: AtomicU64 = AtomicU64::new(0);

/// Whether a pass of ours may use title texture `resource` in `list` now in a way the
/// layouts `ok` hold: the list's record of its layout says so, or it has no record of it
/// (a texture of several subresources; as Darner, the title's order is trusted).
fn layout_holds(list: &HostList, resource: usize, ok: &[D3D12_BARRIER_LAYOUT]) -> bool {
    match recorded_layout(list, resource) {
        Ok(Some(layout)) => ok.iter().any(|l| l.0 as u32 == layout),
        Ok(None) => true,
        Err(()) => false,
    }
}

/// The layout the list's record has for `resource` (none: of several subresources), an error without a copy.
/// What another list not submitted yet leaves it in is not in that record.
fn recorded_layout(list: &HostList, resource: usize) -> Result<Option<u32>, ()> {
    let copy = crate::resource::host_copy(resource as This).ok_or(())?;
    // (The base's `layout_of_now` by subresource: a texture of one subresource only.)
    Ok((copy.shape() == [1, 1, 1]).then(|| list.layout_of_now(&copy, 0)).flatten())
}

/// The layouts a texture can be read by shaders in.
const READABLE: [D3D12_BARRIER_LAYOUT; 6] = [
    D3D12_BARRIER_LAYOUT_COMMON,
    D3D12_BARRIER_LAYOUT_GENERIC_READ,
    D3D12_BARRIER_LAYOUT_SHADER_RESOURCE,
    D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON,
    D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ,
    D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_SHADER_RESOURCE,
];

/// AURA: whether a stage of `t` reads the indirect light where `crate::studio` puts ours.
pub(super) fn studio_reads(t: &crate::pipeline::Translated) -> bool {
    t.used.iter().any(|u| u.kind == ResourceType::Srv && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == crate::studio::INDIRECT)
}

impl State {
    /// Which surfaces a dispatch of the reflections' miss program is of: its first root
    /// constant (`crate::ambient::MISS_OPAQUE`, `MISS_ALPHA`, then water's); `u32::MAX` if
    /// unknown.
    fn miss_layer(&self, p: &HostPipeline) -> u32 {
        p.stages
            .first()
            .map(|s| s.translated())
            .and_then(|t| t.used.iter().find(|u| u.root == RootType::Constants))
            .and_then(|u| match self.roots_ref(true).get(usize::from(u.slot)) {
                Some(Root::Constants(c)) => c.first().copied(),
                _ => None,
            })
            .unwrap_or(u32::MAX)
    }

    /// Whether this dispatch of `p` is the reflections' miss program for opaque surfaces, left
    /// out when the title's rays find nothing (ray tracing off in F1,
    /// [`crate::rt::rays_found`]). Then nearly every ray the screen-space march does not
    /// resolve reaches it, and it gives each the sky's light: on floors seen at a grazing
    /// angle, a white grain the title's denoiser cannot smooth, and tunnels lit as if open to
    /// the sky. Left out, those rays keep what the screen-space passes found. Water's are kept.
    /// With ray tracing on, a ray that reaches it missed for real: it runs.
    pub(super) fn sky_miss_left_out(&self, p: &HostPipeline) -> bool {
        static KEEP: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
        let Some(Role::Miss) = p.stages.first().and_then(|s| s.shader.lighting.ambient) else {
            return false;
        };
        self.miss_layer(p) == crate::ambient::MISS_OPAQUE
            && miss_left_out(
                *KEEP.get_or_init(|| std::env::var_os("LARP_RAYMISS_KEEP").map(|v| v != "0")),
                crate::rt::rays_found(),
                || {
                    (miss_estimated_asked() && crate::ambient::specular_on() || crate::ambient::fill_asked())
                        && crate::ambient::on(Role::Miss)
                },
            )
    }

    /// AURA: whether this dispatch of `p` shades what the title's rays hit, left out when they
    /// find nothing ([`crate::rt::rays_found`]): there is nothing to shade. The counts and the
    /// hits it goes by are the card's; where a pass before it did not write them, they are what
    /// the memory held before, and every GPU hang reported on GTX 16xx cards (39 of 39 whole logs)
    /// was in the list these fill. `LARP_RT_HITS_KEEP=1` runs them.
    pub(super) fn ray_hits_left_out(&self, p: &HostPipeline) -> bool {
        static KEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        p.stages.first().is_some_and(|s| s.shader.lighting.hits)
            && hits_left_out(
                *KEEP.get_or_init(|| std::env::var("LARP_RT_HITS_KEEP").is_ok_and(|v| v.trim() == "1")),
                crate::rt::rays_found(),
            )
    }

    /// After a dispatch of `p` of `role` (`crate::ambient`): the stand-in's passes, if they
    /// recorded anything; the next dispatch sets the title's root signature and pipeline again.
    pub(super) fn after_lighting(&mut self, list: &HostList, p: &HostPipeline, role: Role) {
        crate::studio::note_role(role);
        if !crate::ambient::on(role) {
            crate::ambient::note_role(role, crate::ambient::RoleNote::Off);
            return;
        }
        if self.ambient(list, p, role) {
            self.host_compute_lost();
        }
    }

    /// The stand-in for the indirect light after a dispatch of `p` (`crate::ambient`).
    /// Whether it recorded anything.
    fn ambient(&self, list: &HostList, p: &HostPipeline, role: Role) -> bool {
        let Some(t) = p.stages.first().map(|s| s.translated()) else {
            return false;
        };
        // Which surfaces the miss program's rays are of (its first root constant): water's
        // reflections are left as they are (the depth here is of what lies under it).
        let layer = match role {
            Role::Miss => self.miss_layer(p),
            _ => 0,
        };
        // The alpha layer too unless `LARP_AMBIENT_SPECULAR_ALPHA=0`.
        let alpha_too = !std::env::var("LARP_AMBIENT_SPECULAR_ALPHA").is_ok_and(|v| v.trim() == "0");
        let water = role == Role::Miss && !(layer == crate::ambient::MISS_OPAQUE || (alpha_too && layer == crate::ambient::MISS_ALPHA));
        if water {
            crate::ambient::note_miss(MissNote::Water);
            if layer == crate::ambient::MISS_ALPHA {
                return false;
            }
        }
        if self.heaps[0] == 0 {
            return false;
        }
        let title_heap = crate::descriptor::heap(self.heaps[0] as This);
        let Some(heap) = title_heap.host() else {
            return false;
        };
        // A view of the program's tables at a place it declares, as the title placed it.
        let entry = |kind: ResourceType, (slot, offset): (u8, u32)| {
            t.used.iter().find(|u| u.kind == kind && u.root == RootType::Table && (u.slot, u.table_offset_dwords) == (slot, offset))?;
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else {
                return None;
            };
            // A view of a texture the title placed in its memory is a placed record; its host
            // texture is the one `placed_texture` names.
            let view = crate::descriptor::view(table + u64::from(offset) * 4)?;
            let view = crate::descriptor::host::placed_texture(&view).unwrap_or(view);
            let resource = match view {
                View::Shader(r, _) | View::Unordered(r, ..) => r,
                _ => return None,
            };
            let host = crate::resource::host_resource(resource as This)?;
            // SAFETY: a live resource.
            let desc = unsafe { host.GetDesc() };
            // The host slot the title's program read this entry at: its tables are read through
            // lists of host slots (`State::table_lists`), which name the record's staged view
            // (`crate::descriptor::stage`); the host slot of the same index as the title's is
            // made by nothing else, and the title's heap is larger than the host's. A pass bound
            // there wrote through a null view: with ray tracing off rooms stayed black whatever
            // the estimate. A record not staged: that slot, made from the record now.
            let handle = table + u64::from(offset) * 4;
            if let Some(r) = crate::descriptor::staged_record(handle)
                && let Some(taken) = crate::descriptor::stage::find(&r, &self.live)
            {
                return Some((desc, heap.gpu_handle(taken.index())));
            }
            let index = title_heap.index(handle)?;
            heap.mirror(index, handle, true)?;
            Some((desc, heap.gpu_handle(index)))
        };
        let at = match role {
            Role::Resolve => LIGHT,
            Role::Radiance => RADIANCE,
            Role::Air => AIR,
            Role::Alpha => ALPHA,
            Role::Miss => MISS_LIGHT,
        };
        // A depth-stencil texture's view of its stencil plane is no depth: the estimate made
        // of it puts every point far away with its normal to the camera. (The description's
        // words are D3D12_SHADER_RESOURCE_VIEW_DESC's: a 2D view's plane is word 6.)
        fn stencil_view(view: Option<View>) -> bool {
            let view = view.map(|v| crate::descriptor::host::placed_texture(&v).unwrap_or(v));
            match view {
                Some(View::Shader(_, Some(d))) => matches!(crate::resource::pc_format(d[0]), 22 | 47) || (d[1] == 4 && d[6] == 1),
                _ => false,
            }
        }
        let stencil_at = |(slot, offset): (u8, u32)| {
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(slot)) else {
                return false;
            };
            stencil_view(crate::descriptor::view(table + u64::from(offset) * 4))
        };
        let depth_like = |d: &D3D12_RESOURCE_DESC| {
            use windows::Win32::Graphics::Dxgi::Common::{
                DXGI_FORMAT_D24_UNORM_S8_UINT, DXGI_FORMAT_D32_FLOAT, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, DXGI_FORMAT_R24G8_TYPELESS,
                DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32G8X24_TYPELESS,
            };
            d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
                && matches!(
                    d.Format,
                    DXGI_FORMAT_R32_TYPELESS
                        | DXGI_FORMAT_D32_FLOAT
                        | DXGI_FORMAT_R32G8X24_TYPELESS
                        | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                        | DXGI_FORMAT_R24G8_TYPELESS
                        | DXGI_FORMAT_D24_UNORM_S8_UINT
                )
        };
        // Variants of a program bind their views at other places of their tables than the
        // one found first: the first declared entry of that kind that fits.
        let scan = |kind: ResourceType, fits: &dyn Fn(&D3D12_RESOURCE_DESC) -> bool| {
            t.used
                .iter()
                .filter(|u| u.kind == kind && u.root == RootType::Table)
                .filter(|u| kind != ResourceType::Srv || !stencil_at((u.slot, u.table_offset_dwords)))
                .filter_map(|u| entry(kind, (u.slot, u.table_offset_dwords)))
                .find(|(desc, _)| fits(desc))
        };
        const R11G11B10_FLOAT: i32 = 26;
        let image = match role {
            Role::Miss => entry(ResourceType::Uav, at).or_else(|| {
                scan(ResourceType::Uav, &|d| d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && d.Format.0 == R11G11B10_FLOAT)
            }),
            _ => entry(ResourceType::Uav, at),
        };
        if water {
            // Its light stays the title's; only the empty texels at its edges are filled.
            return image.is_some_and(|(of, image)| {
                of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
                    && of.Format.0 == R11G11B10_FLOAT
                    && crate::ambient::spread_water(
                        list,
                        &Views { image, depth: image, size: [of.Width as u32, of.Height], slices: 1, depth_size: [of.Width as u32, of.Height], exposed: Err("not asked for") },
                    )
            });
        }
        // The neutral probe light has no depth dependency.
        let neutral_view = || {
            let Some(Root::Table(table)) = self.roots_ref(true).get(usize::from(at.0)) else { return false };
            let Some(view) = crate::descriptor::view(table + u64::from(at.1) * 4) else { return false };
            match crate::descriptor::host::placed_texture(&view).unwrap_or(view) {
                View::Unordered(_, _, words) => crate::ambient::neutral_uav(words.as_ref()),
                _ => false,
            }
        };
        if role == Role::Resolve
            && crate::ambient::neutral_level().is_some()
            && neutral_view()
            && let Some((desc, handle)) = image.as_ref()
            && crate::ambient::neutral_after(list, role, desc, *handle)
        {
            return true;
        }
        let usual_depth = |at: (u8, u32)| if stencil_at(at) { None } else { entry(ResourceType::Srv, at) };
        let depth = match role {
            Role::Resolve => usual_depth(DEPTH).or_else(|| {
                let size = image.as_ref().map(|(d, _)| (d.Width, d.Height));
                scan(ResourceType::Srv, &|d| depth_like(d) && size == Some((d.Width, d.Height)))
            }),
            Role::Miss => {
                // The picture's depth: twice the rays' image each way.
                let twice = |d: &D3D12_RESOURCE_DESC| {
                    image.as_ref().is_some_and(|(i, _)| {
                        d.Width.abs_diff(i.Width * 2) <= 1 && u64::from(d.Height).abs_diff(u64::from(i.Height) * 2) <= 1
                    })
                };
                usual_depth(MISS_DEPTH).filter(|(d, _)| twice(d)).or_else(|| {
                    use windows::Win32::Graphics::Dxgi::Common::{
                        DXGI_FORMAT_D32_FLOAT, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32G8X24_TYPELESS,
                    };
                    scan(ResourceType::Srv, &|d| {
                        depth_like(d)
                            && matches!(
                                d.Format,
                                DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                            )
                            && twice(d)
                    })
                })
            }
            Role::Radiance | Role::Air | Role::Alpha => image,
        };
        // The rays' image alone, for a miss program whose tables hold no depth of the picture
        // (`crate::ambient::without_depth`).
        let without_depth = |of: &D3D12_RESOURCE_DESC, image: D3D12_GPU_DESCRIPTOR_HANDLE| {
            role == Role::Miss
                && of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
                && of.Format.0 == R11G11B10_FLOAT
                && crate::ambient::without_depth(
                    list,
                    &Views { image, depth: image, size: [of.Width as u32, of.Height], slices: 1, depth_size: [of.Width as u32, of.Height], exposed: Err("not asked for") },
                )
        };
        // The light around in every texel of the rays' image, whatever depth the tables hold
        // (`LARP_AMBIENT_SPECULAR_FILL=1`).
        if role == Role::Miss && crate::ambient::fill_asked() && image.as_ref().is_some_and(|(of, image)| without_depth(of, *image)) {
            crate::ambient::note_miss(MissNote::Bound);
            return true;
        }
        let (Some((of, image)), Some((seen, depth))) = (image, depth) else {
            once!(?role, "no stand-in for the indirect light: other tables");
            crate::ambient::note_role(role, crate::ambient::RoleNote::NoViews);
            let bound = image.is_some_and(|(of, image)| without_depth(&of, image));
            if role == Role::Miss {
                crate::ambient::note_miss(if bound { MissNote::Bound } else { MissNote::NotReady });
            }
            return bound;
        };
        // (R32_UINT holding R9G9B9E5; R11G11B10_FLOAT.)
        let format = if role == Role::Resolve { 42 } else { R11G11B10_FLOAT };
        let volume = of.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D;
        // The miss program's image is of half the picture's size, its depth (32-bit) of the whole.
        let sizes = match role {
            Role::Miss => {
                use windows::Win32::Graphics::Dxgi::Common::{
                    DXGI_FORMAT_D32_FLOAT, DXGI_FORMAT_D32_FLOAT_S8X24_UINT, DXGI_FORMAT_R32_FLOAT, DXGI_FORMAT_R32_TYPELESS,
                    DXGI_FORMAT_R32G8X24_TYPELESS,
                };
                matches!(
                    seen.Format,
                    DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_R32_FLOAT | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                ) && seen.Width >= of.Width
                    && seen.Height >= of.Height
                    && seen.Width <= of.Width * 4
            }
            _ => (seen.Width, seen.Height) == (of.Width, of.Height),
        };
        if of.Format.0 != format || !sizes || volume != matches!(role, Role::Air | Role::Alpha) {
            once!(?role, format = of.Format.0, "no stand-in for the indirect light: another image");
            crate::ambient::note_role(role, crate::ambient::RoleNote::OtherImage);
            if without_depth(&of, image) {
                crate::ambient::note_miss(MissNote::Bound);
                return true;
            }
            if role == Role::Miss {
                crate::ambient::note_miss(MissNote::NotReady);
            }
            return false;
        }
        let exposed = if role == Role::Resolve {
            let found = p.stages.first().ok_or("no program").and_then(|s| self.exposed(list, s, crate::ambient::EXPOSED, true));
            crate::ambient::exposure::note_resolve(found.map(|f| f.1));
            found.map(|f| f.0)
        } else {
            Err("not asked for")
        };
        let ran = crate::ambient::after(
            list,
            role,
            &Views { image, depth, size: [of.Width as u32, of.Height], slices: u32::from(of.DepthOrArraySize), depth_size: [seen.Width as u32, seen.Height], exposed },
        );
        if ran && role == Role::Miss {
            crate::ambient::note_miss(MissNote::Ran(layer));
        }
        crate::ambient::note_role(role, if ran { crate::ambient::RoleNote::Ran } else { crate::ambient::RoleNote::Off });
        ran
    }

    /// AURA: the buffer with one over the title's pre-exposure and the pre-exposure that `stage` reads at dword
    /// `offset` of the frame's table: where it is on the card and in the title's memory, or why it is not known.
    /// (A structure of 16 bytes, so a shader resource and no constant buffer, which is what v13 looked for.)
    fn exposed(&self, list: &HostList, stage: &crate::pipeline::host::Stage, offset: u32, compute: bool) -> Result<(u64, u64), &'static str> {
        const BYTES: u64 = 16;
        let u = stage
            .translated()
            .used
            .iter()
            .find(|u| u.kind == ResourceType::Srv && u.root == RootType::Table && u.table_offset_dwords == offset && u.dwords == 4 && u64::from(u.stride) == BYTES)
            .ok_or("the program has no such buffer")?;
        let Some(Root::Table(table)) = self.roots_ref(compute).get(usize::from(u.slot)) else { return Err("its table is not set") };
        let view = crate::descriptor::view(table + u64::from(offset) * 4).ok_or("its table has no view there")?;
        let (copy, address, len) = crate::descriptor::host::buffer_copy(&view).ok_or("its buffer is not on the card")?;
        if len < BYTES || copy.left(address) < BYTES {
            return Err("its buffer is too short");
        }
        let gpu = copy.gpu(address);
        if gpu % 4 != 0 {
            return Err("its buffer is not on four bytes");
        }
        // As the program's own bind asked for it a moment ago: held by the list, and brought up to date with it.
        copy.refresh(list, address, BYTES, crate::askwhy::Ask::sized(crate::askwhy::Who::TableSrv, BYTES));
        Ok((gpu, address))
    }

    /// AURA: after a draw that may be the exposure's or the final pass's (`crate::lighttrace`).
    pub(super) fn note_light(&mut self, list: &HostList) {
        use crate::ambient::exposure;
        let Some(stage) = crate::pipeline::peek_host_pipeline(self.pipeline as This).and_then(|p| p.stages.last()) else { return };
        let exposure = stage.shader.hash == exposure::PROGRAM;
        let pass = if exposure { None } else { crate::lighttrace::final_pass(&stage.shader.hash) };
        if !exposure && pass.is_none() {
            return;
        }
        let Some(target) = self.targets.first().and_then(|&t| crate::resource::host_resource(t as This)) else { return };
        let Some(program) = pass else { return exposure::note_texel(list, &target) };
        // The title's own constants, as far as the processor wrote them: the local exposure's in the one at
        // 0x540. (What is at 0x80 is no constant buffer: `exposed`.)
        let read = |entry: u32, from: u64| -> Option<[f32; 5]> {
            let t = stage.translated();
            let u = t.used.iter().find(|u| u.kind == ResourceType::Cbv && u.root == RootType::Table && u.table_offset_dwords == entry)?;
            let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(u.slot)) else { return None };
            let Some(View::Constant(address, size)) = crate::descriptor::view(table + u64::from(entry) * 4) else { return None };
            let mut bytes = [0u8; 20];
            (from + 20 <= u64::from(size) && crate::host::read_into((address + from) as *const u8, &mut bytes))
                .then(|| std::array::from_fn(|n| f32::from_le_bytes([bytes[n * 4], bytes[n * 4 + 1], bytes[n * 4 + 2], bytes[n * 4 + 3]])))
        };
        let pass = crate::lighttrace::Pass { program, local: read(336, 0x3c0).unwrap_or([f32::NAN; 5]) };
        let exposed = self.exposed(list, stage, crate::ambient::EXPOSED_FINAL, false);
        exposure::note_picture(list, &target, pass);
        if exposure::note_final(list, exposed) {
            self.host_compute_lost();
        }
    }

    /// Before a draw of `p` (`crate::mirror`): the draw that makes a mirror view's material
    /// mask names the image of its surfaces' colour; right before the sky is drawn into its
    /// lit image the light around is added there.
    pub(super) fn mirror_part(&mut self, list: &HostList, p: &HostPipeline) {
        if let Some(frames) = crate::studio::page()
            && let Some(stage) = p.stages.iter().find(|s| s.shader.lighting.studio)
        {
            self.studio_light(list, stage, frames);
        }
        let Some(part) = p.stages.iter().find_map(|s| s.shader.lighting.mirror) else { return };
        match part {
            crate::mirror::Part::Mask => self.mirror_colour(p),
            crate::mirror::Part::Sky => {
                if self.mirror_light(list) {
                    // AURA: all of it, not the compute state alone: that pass draws, with a heap, a root
                    // signature, a target and a viewport of its own, and the title's sky came next with them.
                    self.after_foreign(list);
                }
            }
        }
    }

    /// AURA: before a draw whose `stage` lights one kind of material on the page of the two leads, `frames`
    /// into it (`crate::studio`): our light, for the draw's own list of views (`State::stage_lists`).
    fn studio_light(&mut self, list: &HostList, stage: &crate::pipeline::host::Stage, frames: u32) {
        use crate::studio::{EXPOSED, Given, INDIRECT, NORMALS, light_fits, normals_fit, say};
        let texture = |(slot, offset): (u8, u32)| {
            let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(slot)) else { return Err("its table is not set") };
            let view = crate::descriptor::view(table + u64::from(offset) * 4).ok_or("no view")?;
            let View::Shader(resource, _) = crate::descriptor::host::placed_texture(&view).unwrap_or(view.clone()) else { return Err("a view of no texture") };
            if resource == 0 {
                return Err("a null view");
            }
            let texture = crate::resource::host_resource(resource as This).ok_or("a texture not on the card")?;
            // As before the title's own read: another object's texels in the same memory are copied first.
            super::readable(list, ResourceType::Srv, &view, None).map_err(|_| "a texture not ready")?;
            // SAFETY: a plain query on a live resource.
            Ok((texture, unsafe { texture.GetDesc() }, resource))
        };
        let (normals, theirs) = (texture(NORMALS), texture(INDIRECT));
        let exposed = self.exposed(list, stage, EXPOSED, false);
        let camera = crate::rtproxy::camera();
        let made = match &normals {
            _ if !stage.plan.lists || !studio_reads(stage.translated()) => Err("the program reads its light elsewhere"),
            Err(why) => Err(*why),
            Ok((_, d, _)) if !normals_fit(d) => Err("the normals are of another kind"),
            // (Not asked of the record, which v21 had against them on each visit: the title's own draw reads
            // this texture here, and a layout that holds a pixel shader's read holds a compute shader's.)
            Ok((normals, ..)) => crate::studio::light(
                list,
                frames,
                &Given {
                    normals,
                    title: theirs.as_ref().ok().filter(|(_, d, r)| light_fits(d) && layout_holds(list, *r, &READABLE)).map(|t| t.0),
                    exposed: exposed.ok().map(|e| e.0),
                    camera,
                },
            ),
        };
        say(frames, || {
            let of = |t: &Result<(&ID3D12Resource, D3D12_RESOURCE_DESC, usize), &str>| match t {
                Ok((_, d, r)) => format!("{}x{} format {} texture {r:#x} recorded layout {:?} in list {}", d.Width, d.Height, d.Format.0, recorded_layout(list, *r), list.id()),
                Err(why) => (*why).to_owned(),
            };
            format!(
                "{} | the title's indirect light there: {} | normals: {} | pre-exposure: {} | camera: {camera:?}",
                match &made {
                    Ok(_) => "the two are given our light".to_owned(),
                    Err(why) => format!("left as it is ({why})"),
                },
                of(&theirs),
                of(&normals),
                exposed.err().unwrap_or("there")
            )
        });
        let Ok((light, recorded)) = made else { return };
        if recorded {
            self.after_foreign(list);
        }
        self.studio = Some(light);
    }

    /// AURA: after a draw of a few vertices while the title's indirect light is not put together: whether it
    /// was the exposure's (`crate::studio`).
    pub(super) fn note_exposure_ran(&self) {
        let last = crate::pipeline::peek_host_pipeline(self.pipeline as This).and_then(|p| p.stages.last());
        if last.is_some_and(|s| s.shader.hash == crate::ambient::exposure::PROGRAM) {
            crate::studio::note_exposure();
        }
    }

    /// The draw that makes a mirror view's material mask: the first 2D 8-bit colour texture
    /// among its stages' views is the view's colour.
    fn mirror_colour(&self, p: &HostPipeline) {
        for stage in &p.stages {
            let t = stage.translated();
            for u in t.used.iter().filter(|u| u.kind == ResourceType::Srv && u.root == RootType::Table) {
                let Some(Root::Table(table)) = self.roots_ref(false).get(usize::from(u.slot)) else {
                    continue;
                };
                let Some(view) = crate::descriptor::view(table + u64::from(u.table_offset_dwords) * 4) else {
                    continue;
                };
                let view = crate::descriptor::host::placed_texture(&view).unwrap_or(view);
                let View::Shader(resource, _) = view else {
                    continue;
                };
                let Some(texture) = crate::resource::host_resource(resource as This) else {
                    continue;
                };
                // SAFETY: a live resource.
                let d = unsafe { texture.GetDesc() };
                if d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && matches!(d.Format.0, 27..=29) {
                    crate::mirror::note_colour(resource);
                    return;
                }
            }
        }
    }

    /// Before the sky is drawn into a mirror view's lit image (this draw's first target): the
    /// light around, added there within the draw's scissor. True if the pass was recorded (it
    /// leaves its own state on the host list).
    fn mirror_light(&self, list: &HostList) -> bool {
        let (Some(&lit), Some(colour)) = (self.targets.first(), crate::mirror::colour()) else {
            return false;
        };
        if crate::mirror::level() == 0.0 || colour == lit || crate::rt::rays_found() {
            return false;
        }
        let rect = match (self.scissors.first(), self.viewports.first()) {
            (Some(rect), _) => *rect,
            (None, Some(v)) => RECT {
                left: v.TopLeftX as i32,
                top: v.TopLeftY as i32,
                right: (v.TopLeftX + v.Width) as i32,
                bottom: (v.TopLeftY + v.Height) as i32,
            },
            (None, None) => return false,
        };
        // The title's barriers put the lit image in the render-target layout for the sky's
        // draw; the colour was read by the mask's draw. Not drawn where the list's record says
        // otherwise (counted).
        if !layout_holds(list, lit, &[D3D12_BARRIER_LAYOUT_RENDER_TARGET]) || !layout_holds(list, colour, &READABLE) {
            if MIRROR_HELD.fetch_add(1, Ordering::Relaxed) == 0 {
                tracing::info!("mirror light: a texture is in another layout here; held back (counted once)");
            }
            return false;
        }
        crate::mirror::light(list, lit as This, colour as This, rect)
    }
}

#[cfg(test)]
mod tests {
    use super::{hits_left_out, miss_left_out};

    #[test]
    fn hits_are_shaded_only_when_rays_find_something() {
        assert!(hits_left_out(false, false));
        assert!(!hits_left_out(false, true));
        assert!(!hits_left_out(true, false));
    }

    #[test]
    fn an_explicit_keep_decides_and_the_estimate_is_not_asked() {
        assert!(!miss_left_out(Some(true), false, || panic!("not asked")));
        assert!(miss_left_out(Some(false), true, || panic!("not asked")));
    }

    #[test]
    fn unset_it_runs_with_rays_and_with_the_estimate() {
        assert!(!miss_left_out(None, true, || panic!("not asked with rays")));
        assert!(miss_left_out(None, false, || false));
        assert!(!miss_left_out(None, false, || true));
    }
}
