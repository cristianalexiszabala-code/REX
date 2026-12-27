//! La gráfica del celular por Vulkan, para los núcleos que saben usarla (PSP). El núcleo crea el aparato y pinta en
//! sus propias imágenes; REX toma la última, le pone la nitidez y la lleva a la ventana, y hace también las imágenes
//! intermedias. Es la pareja de grafica.rs (OpenGL): mismos ajustes, mismo resultado.
//!
//! El núcleo llama a `poner_imagen`, `trancar`… desde sus propios hilos: por eso eso vive en variables aparte y
//! nunca toca `GRAFICA`. Firmado: CAZU
use crate::grafica::{escalar, pasos, plan, Paso, INVENTADAS, MEDIAS, SIN_MEDIAS, VENTANA};
use ash::vk;
use std::ffi::{c_char, c_uint, c_void, CStr};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::SeqCst};
use std::sync::{Condvar, Mutex};

type R<T> = Result<T, String>;
const CELULAR: bool = cfg!(target_os = "android");
/// Imágenes del núcleo que pueden estar en camino a la vez.
const TANDA: usize = 3;
/// Imágenes que puede haber en la pantalla por cada una del juego (30 en 90 Hz: tres).
const VECES: usize = 3;
const NIVELES: usize = 4;

/* ---------------- lo que pide libretro (libretro_vulkan.h) ---------------- */
#[repr(C)]
#[derive(Clone, Copy)]
struct Imagen { vista: vk::ImageView, estado: vk::ImageLayout, info: vk::ImageViewCreateInfo<'static> }
#[repr(C)]
struct Aparato { gpu: vk::PhysicalDevice, equipo: vk::Device, cola: vk::Queue, familia: u32, cola2: vk::Queue, familia2: u32 }
type Nombres = *const *const c_char;
/// `retro_hw_render_context_negotiation_interface_vulkan`; de la versión 2 REX no usa nada.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Trato {
    tipo: c_uint, version: c_uint,
    info: Option<unsafe extern "C" fn() -> *const vk::ApplicationInfo<'static>>,
    crear: Option<unsafe extern "C" fn(*mut Aparato, vk::Instance, vk::PhysicalDevice, vk::SurfaceKHR, vk::PFN_vkGetInstanceProcAddr, Nombres, c_uint, Nombres, c_uint, *const vk::PhysicalDeviceFeatures) -> bool>,
    soltar: Option<unsafe extern "C" fn()>,
}
#[repr(C)]
struct Mesa {
    tipo: c_uint, version: c_uint, dueño: *mut c_void,
    instancia: vk::Instance, gpu: vk::PhysicalDevice, equipo: vk::Device,
    de_equipo: vk::PFN_vkGetDeviceProcAddr, de_instancia: vk::PFN_vkGetInstanceProcAddr,
    cola: vk::Queue, familia: c_uint,
    poner_imagen: unsafe extern "C" fn(*mut c_void, *const Imagen, u32, *const vk::Semaphore, u32),
    turno: unsafe extern "C" fn(*mut c_void) -> u32,
    turnos: unsafe extern "C" fn(*mut c_void) -> u32,
    ordenes: unsafe extern "C" fn(*mut c_void, u32, *const vk::CommandBuffer),
    esperar: unsafe extern "C" fn(*mut c_void),
    trancar: unsafe extern "C" fn(*mut c_void),
    soltar: unsafe extern "C" fn(*mut c_void),
    avisar: unsafe extern "C" fn(*mut c_void, vk::Semaphore),
}

static TRATO: Mutex<Option<usize>> = Mutex::new(None);
static MESA: AtomicUsize = AtomicUsize::new(0);
static ULTIMA: Mutex<Option<(vk::ImageView, vk::Image, vk::ImageLayout)>> = Mutex::new(None);
static TURNO: AtomicU32 = AtomicU32::new(0);
/// La cola es una sola para el núcleo y REX, y no aguanta que le hablen dos a la vez.
static COLA: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
/// Con qué esperar a la gráfica desde los hilos del núcleo.
static ESPERA: Mutex<Option<(ash::Device, [[vk::Fence; VECES]; TANDA])>> = Mutex::new(None);

unsafe extern "C" fn poner_imagen(_: *mut c_void, i: *const Imagen, _: u32, _: *const vk::Semaphore, _: u32) {
    let x = (!i.is_null()).then(|| unsafe { ((*i).vista, (*i).info.image, (*i).estado) });
    *ULTIMA.lock().unwrap_or_else(|e| e.into_inner()) = x;
}
unsafe extern "C" fn turno(_: *mut c_void) -> u32 { TURNO.load(SeqCst) }
unsafe extern "C" fn turnos(_: *mut c_void) -> u32 { (1 << TANDA) - 1 }
unsafe extern "C" fn ordenes(_: *mut c_void, _: u32, _: *const vk::CommandBuffer) {}
unsafe extern "C" fn avisar(_: *mut c_void, _: vk::Semaphore) {}
unsafe extern "C" fn esperar(_: *mut c_void) {
    let x = ESPERA.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(d, f)| (d.clone(), f[TURNO.load(SeqCst) as usize]));
    if let Some((d, f)) = x { unsafe { let _ = d.wait_for_fences(&f, true, 2_000_000_000); } }
}
unsafe extern "C" fn trancar(_: *mut c_void) {
    let mut o = COLA.0.lock().unwrap_or_else(|e| e.into_inner());
    while *o { o = COLA.1.wait(o).unwrap_or_else(|e| e.into_inner()) }
    *o = true;
}
unsafe extern "C" fn soltar(_: *mut c_void) { *COLA.0.lock().unwrap_or_else(|e| e.into_inner()) = false; COLA.1.notify_one(); }
fn en_cola<T>(f: impl FnOnce() -> T) -> T { unsafe { trancar(std::ptr::null_mut()); let r = f(); soltar(std::ptr::null_mut()); r } }

/// SET_HW_RENDER_CONTEXT_NEGOTIATION_INTERFACE
pub fn poner_trato(t: *const Trato) { *TRATO.lock().unwrap_or_else(|e| e.into_inner()) = (!t.is_null()).then_some(t as usize) }
/// GET_HW_RENDER_INTERFACE: null hasta que la gráfica está montada.
pub fn mesa() -> *const c_void { MESA.load(SeqCst) as *const c_void }

fn ext(l: &[vk::ExtensionProperties], n: &CStr) -> bool { l.iter().any(|x| x.extension_name_as_c_str() == Ok(n)) }
/// ¿Este aparato tiene un Vulkan con el que se pueda mostrar algo? Se pregunta antes de abrir el juego: el núcleo no
/// deja arrepentirse después.
pub fn sirve() -> bool {
    let f = || -> Option<bool> { unsafe {
        let e = ash::Entry::load().ok()?;
        let i = e.create_instance(&vk::InstanceCreateInfo::default().application_info(&vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_0)), None).ok()?;
        let g = i.enumerate_physical_devices().unwrap_or_default();
        let bien = g.iter().any(|g| ext(&i.enumerate_device_extension_properties(*g).unwrap_or_default(), ash::khr::swapchain::NAME));
        i.destroy_instance(None);
        Some(bien)
    } };
    f().unwrap_or(false)
}

fn mal(que: &'static str) -> impl Fn(vk::Result) -> String { move |e| format!("Vulkan: {que} ({e})") }

/// Una imagen de REX, para pintar en ella y leerla después.
#[derive(Clone, Copy, Default)]
struct Lamina { imagen: vk::Image, memoria: vk::DeviceMemory, vista: vk::ImageView, marco: vk::Framebuffer, w: u32, h: u32 }
#[derive(Clone, Copy)]
struct Destino { marco: vk::Framebuffer, pase: vk::RenderPass, w: u32, h: u32 }

struct Ventana { sup: vk::SurfaceKHR, cadena: vk::SwapchainKHR, vistas: Vec<vk::ImageView>, marcos: Vec<vk::Framebuffer>, listas: Vec<vk::Semaphore>, pase: vk::RenderPass, w: u32, h: u32, espera: bool, grande: bool }

struct Medias { w: u32, h: u32, imagen: [Lamina; 2], gris: [[Lamina; NIVELES]; 2], mov: [[Lamina; NIVELES]; 2], medio: Lamina, cual: usize, hay: bool }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Obra { Copia, Bordes, Punto, Escala, Gris, Busca, Centro, Mezcla }
macro_rules! spv { ($n:literal) => { include_bytes!(concat!("../sombras/", $n, ".spv")) } }
impl Obra {
    fn codigo(self) -> (&'static [u8], &'static [u8]) {
        match self {
            Obra::Copia => (spv!("vertice.vert"), spv!("copia.frag")),
            Obra::Bordes => (spv!("vertice.vert"), spv!("bordes.frag")),
            Obra::Punto => (spv!("vertice.vert"), spv!("punto.frag")),
            Obra::Escala => (spv!("vertice.vert"), spv!("escala.frag")),
            Obra::Gris => (spv!("vertice.vert"), spv!("gris.frag")),
            Obra::Busca => (spv!("vertice.vert"), spv!("busca.frag")),
            Obra::Centro => (spv!("vertice.vert"), spv!("centro.frag")),
            Obra::Mezcla => (spv!("mezcla.vert"), spv!("mezcla.frag")),
        }
    }
}

const COLOR: vk::Format = vk::Format::R8G8B8A8_UNORM;
const GRIS: vk::Format = vk::Format::R8_UNORM;
const MOVER: vk::Format = vk::Format::R16G16B16A16_SINT;

pub struct Vulkan {
    _entrada: ash::Entry, ins: ash::Instance, sup: ash::khr::surface::Instance, dev: ash::Device, cad: ash::khr::swapchain::Device,
    gpu: vk::PhysicalDevice, cola: vk::Queue, familia: u32, con_hora: bool,
    ordenes: vk::CommandPool, cb: [[vk::CommandBuffer; VECES]; TANDA], cerca: [[vk::Fence; VECES]; TANDA], libre: [[vk::Semaphore; VECES]; TANDA],
    fichas: [[vk::DescriptorPool; VECES]; TANDA], lay: vk::DescriptorSetLayout, tubo: vk::PipelineLayout, suave: vk::Sampler, duro: vk::Sampler,
    pases: Vec<(vk::Format, bool, vk::RenderPass)>, obras: Vec<(Obra, vk::RenderPass, vk::Pipeline)>, cache: vk::PipelineCache,
    ventana: Option<Ventana>, nativa: usize, medias: Option<Medias>, medio: [Lamina; 2], sin_medias: bool, fase: bool, hora: i64, ritmo: i64, mesa: *mut Mesa, trato: Trato, vieja: bool, tam: (u32, u32),
    pub perdida: bool,
}
unsafe impl Send for Vulkan {}

#[repr(C)]
#[derive(Clone, Copy)]
struct Datos { u: [f32; 4], v: [f32; 3] }

impl Vulkan {
    pub fn nueva() -> R<Self> { unsafe {
        let t = TRATO.lock().unwrap_or_else(|e| e.into_inner()).ok_or("El emulador no sabe usar Vulkan")? as *const Trato;
        // Los campos de la versión 1 están en las dos; los de la 2 no se leen.
        let trato = *t;
        let entrada = ash::Entry::load().map_err(|_| "Este celular no tiene Vulkan")?;
        let hay = entrada.enumerate_instance_extension_properties(None).unwrap_or_default();
        let mut quiere = vec![ash::khr::surface::NAME];
        quiere.push(if CELULAR { ash::khr::android_surface::NAME } else { ash::ext::headless_surface::NAME });
        if quiere.iter().any(|n| !ext(&hay, n)) { return Err("El Vulkan de este celular no puede mostrar imágenes".into()) }
        // El núcleo pregunta por funciones que en Vulkan 1.0 son extensiones de la instancia, y no avisa cuáles necesita.
        if ext(&hay, ash::khr::get_physical_device_properties2::NAME) { quiere.push(ash::khr::get_physical_device_properties2::NAME) }
        let quiere: Vec<_> = quiere.iter().map(|n| n.as_ptr()).collect();
        let mut info = trato.info.map(|f| f()).filter(|p| !p.is_null()).map_or(vk::ApplicationInfo::default(), |p| *p);
        let puede = entrada.try_enumerate_instance_version().ok().flatten().unwrap_or(vk::API_VERSION_1_0);
        info.api_version = info.api_version.max(vk::API_VERSION_1_1.min(puede));
        let ins = entrada.create_instance(&vk::InstanceCreateInfo::default().application_info(&info).enabled_extension_names(&quiere), None).map_err(mal("no arranca"))?;
        let sup = ash::khr::surface::Instance::new(&entrada, &ins);
        let crear = trato.crear.ok_or("El emulador no sabe usar Vulkan")?;
        // La hora exacta de cada imagen, donde exista: así las intermedias salen parejas.
        let pide = [ash::khr::swapchain::NAME.as_ptr(), ash::google::display_timing::NAME.as_ptr()];
        let mut a: Aparato = std::mem::zeroed();
        let nada = vk::PhysicalDeviceFeatures::default();
        if !crear(&mut a, ins.handle(), vk::PhysicalDevice::null(), vk::SurfaceKHR::null(), entrada.static_fn().get_instance_proc_addr, pide.as_ptr(), 2, std::ptr::null(), 0, &nada) {
            ins.destroy_instance(None);
            return Err("El Vulkan de este celular no alcanza para el juego. Elige OpenGL.".into());
        }
        let dev = ash::Device::load(ins.fp_v1_0(), a.equipo);
        let e = ins.enumerate_device_extension_properties(a.gpu).unwrap_or_default();
        let con_hora = ext(&e, ash::google::display_timing::NAME);
        let cad = ash::khr::swapchain::Device::new(&ins, &dev);
        let p = ins.get_physical_device_properties(a.gpu);
        crate::nucleo::apuntar(&format!("gráfica: Vulkan {}.{} · {}", vk::api_version_major(p.api_version), vk::api_version_minor(p.api_version), p.device_name_as_c_str().map(|x| x.to_string_lossy()).unwrap_or_default()));

        let ordenes = dev.create_command_pool(&vk::CommandPoolCreateInfo::default().queue_family_index(a.familia).flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER), None).map_err(mal("órdenes"))?;
        let b = dev.allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(ordenes).command_buffer_count((VECES * TANDA) as u32)).map_err(mal("órdenes"))?;
        let clase = |n| vk::DescriptorSetLayoutBinding::default().binding(n).descriptor_count(1).descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER).stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT);
        let lay = dev.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&[clase(0), clase(1), clase(2), clase(3), clase(4)]), None).map_err(mal("lecturas"))?;
        let empuja = [vk::PushConstantRange::default().size(28).stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)];
        let tubo = dev.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&[lay]).push_constant_ranges(&empuja), None).map_err(mal("lecturas"))?;
        let filtro = |f| vk::SamplerCreateInfo::default().mag_filter(f).min_filter(f).address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE).address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE).address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE);
        let suave = dev.create_sampler(&filtro(vk::Filter::LINEAR), None).map_err(mal("filtro"))?;
        let duro = dev.create_sampler(&filtro(vk::Filter::NEAREST), None).map_err(mal("filtro"))?;
        let (mut cb, mut cerca, mut libre, mut fichas) = ([[vk::CommandBuffer::null(); VECES]; TANDA], [[vk::Fence::null(); VECES]; TANDA], [[vk::Semaphore::null(); VECES]; TANDA], [[vk::DescriptorPool::null(); VECES]; TANDA]);
        for i in 0..TANDA { for k in 0..VECES {
            cb[i][k] = b[i * VECES + k];
            cerca[i][k] = dev.create_fence(&vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED), None).map_err(mal("esperas"))?;
            libre[i][k] = dev.create_semaphore(&vk::SemaphoreCreateInfo::default(), None).map_err(mal("esperas"))?;
            let n = [vk::DescriptorPoolSize::default().ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER).descriptor_count(100)];
            fichas[i][k] = dev.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(20).pool_sizes(&n), None).map_err(mal("lecturas"))?;
        } }
        let cache = dev.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default(), None).map_err(mal("caché"))?;
        TURNO.store(0, SeqCst);
        *ULTIMA.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *ESPERA.lock().unwrap_or_else(|e| e.into_inner()) = Some((dev.clone(), cerca));
        let mesa = Box::into_raw(Box::new(Mesa { tipo: 0, version: 5, dueño: std::ptr::null_mut(), instancia: ins.handle(), gpu: a.gpu, equipo: a.equipo,
            de_equipo: ins.fp_v1_0().get_device_proc_addr, de_instancia: entrada.static_fn().get_instance_proc_addr, cola: a.cola, familia: a.familia,
            poner_imagen, turno, turnos, ordenes: self::ordenes, esperar, trancar, soltar, avisar }));
        MESA.store(mesa as usize, SeqCst);
        let mut yo = Vulkan { _entrada: entrada, ins, sup, dev, cad, gpu: a.gpu, cola: a.cola, familia: a.familia, con_hora, ordenes, cb, cerca, libre, fichas, lay, tubo, suave, duro,
            pases: vec![], obras: vec![], cache, ventana: None, nativa: 0, medias: None, medio: Default::default(), sin_medias: false, fase: false, hora: 0, ritmo: 0, mesa, trato, vieja: false, tam: (0, 0), perdida: false };
        yo.revisar_ventana()?;
        Ok(yo)
    } }

    /* ---------------- piezas ---------------- */
    /// Cómo se pinta en una imagen de esta forma. `sale`: es la de la pantalla.
    unsafe fn pase(&mut self, forma: vk::Format, sale: bool) -> R<vk::RenderPass> { unsafe {
        if let Some(x) = self.pases.iter().find(|x| x.0 == forma && x.1 == sale) { return Ok(x.2) }
        let a = [vk::AttachmentDescription::default().format(forma).samples(vk::SampleCountFlags::TYPE_1).load_op(vk::AttachmentLoadOp::DONT_CARE).store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE).stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED).final_layout(if sale { vk::ImageLayout::PRESENT_SRC_KHR } else { vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL })];
        let c = [vk::AttachmentReference::default().attachment(0).layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
        let s = [vk::SubpassDescription::default().pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS).color_attachments(&c)];
        let (pinta, lee) = (vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::VERTEX_SHADER | vk::PipelineStageFlags::FRAGMENT_SHADER);
        let mut d = vec![vk::SubpassDependency::default().src_subpass(vk::SUBPASS_EXTERNAL).dst_subpass(0).src_stage_mask(pinta | lee).dst_stage_mask(pinta)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE).dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
        if !sale { d.push(vk::SubpassDependency::default().src_subpass(0).dst_subpass(vk::SUBPASS_EXTERNAL).src_stage_mask(pinta).dst_stage_mask(lee | vk::PipelineStageFlags::TRANSFER)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE).dst_access_mask(vk::AccessFlags::SHADER_READ | vk::AccessFlags::TRANSFER_READ)) }
        let p = self.dev.create_render_pass(&vk::RenderPassCreateInfo::default().attachments(&a).subpasses(&s).dependencies(&d), None).map_err(mal("pase"))?;
        self.pases.push((forma, sale, p));
        Ok(p)
    } }
    unsafe fn obra(&mut self, o: Obra, pase: vk::RenderPass) -> R<vk::Pipeline> { unsafe {
        if let Some(x) = self.obras.iter().find(|x| x.0 == o && x.1 == pase) { return Ok(x.2) }
        let (v, f) = o.codigo();
        let modulo = |b: &[u8]| {
            let c: Vec<u32> = b.chunks_exact(4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]])).collect();
            self.dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&c), None).map_err(mal("programa"))
        };
        let (v, f) = (modulo(v)?, modulo(f)?);
        let e = [(vk::ShaderStageFlags::VERTEX, v), (vk::ShaderStageFlags::FRAGMENT, f)].map(|(s, m)| vk::PipelineShaderStageCreateInfo::default().stage(s).module(m).name(c"main"));
        let (ve, en) = (vk::PipelineVertexInputStateCreateInfo::default(), vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST));
        let vi = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let ra = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.0);
        let mu = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let me = [vk::PipelineColorBlendAttachmentState::default().color_write_mask(vk::ColorComponentFlags::RGBA)];
        let mz = vk::PipelineColorBlendStateCreateInfo::default().attachments(&me);
        let di = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
        let i = [vk::GraphicsPipelineCreateInfo::default().stages(&e).vertex_input_state(&ve).input_assembly_state(&en).viewport_state(&vi).rasterization_state(&ra)
            .multisample_state(&mu).color_blend_state(&mz).dynamic_state(&di).layout(self.tubo).render_pass(pase)];
        let p = self.dev.create_graphics_pipelines(self.cache, &i, None);
        self.dev.destroy_shader_module(v, None);
        self.dev.destroy_shader_module(f, None);
        let p = p.map_err(|(_, e)| mal("programa")(e))?[0];
        self.obras.push((o, pase, p));
        Ok(p)
    } }
    unsafe fn memoria(&self, r: vk::MemoryRequirements, como: vk::MemoryPropertyFlags) -> R<vk::DeviceMemory> { unsafe {
        let m = self.ins.get_physical_device_memory_properties(self.gpu);
        let i = (0..m.memory_type_count).find(|i| r.memory_type_bits >> i & 1 == 1 && m.memory_types[*i as usize].property_flags.contains(como)).ok_or("La gráfica no tiene esa memoria")?;
        self.dev.allocate_memory(&vk::MemoryAllocateInfo::default().allocation_size(r.size).memory_type_index(i), None).map_err(mal("sin memoria"))
    } }
    unsafe fn lamina(&mut self, forma: vk::Format, w: u32, h: u32) -> R<Lamina> { unsafe {
        let pase = self.pase(forma, false)?;
        let mut l = Lamina { w, h, ..Default::default() };
        let r = (|| -> R<()> {
            l.imagen = self.dev.create_image(&vk::ImageCreateInfo::default().image_type(vk::ImageType::TYPE_2D).format(forma).extent(vk::Extent3D { width: w, height: h, depth: 1 }).mip_levels(1).array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1).usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_SRC), None).map_err(mal("imagen"))?;
            l.memoria = self.memoria(self.dev.get_image_memory_requirements(l.imagen), vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
            self.dev.bind_image_memory(l.imagen, l.memoria, 0).map_err(mal("imagen"))?;
            l.vista = self.vista(l.imagen, forma)?;
            l.marco = self.dev.create_framebuffer(&vk::FramebufferCreateInfo::default().render_pass(pase).attachments(&[l.vista]).width(w).height(h).layers(1), None).map_err(mal("imagen"))?;
            Ok(())
        })();
        if let Err(e) = r { self.soltar_lamina(l); return Err(e) }
        Ok(l)
    } }
    unsafe fn vista(&self, i: vk::Image, forma: vk::Format) -> R<vk::ImageView> { unsafe {
        self.dev.create_image_view(&vk::ImageViewCreateInfo::default().image(i).view_type(vk::ImageViewType::TYPE_2D).format(forma)
            .subresource_range(TODA), None).map_err(mal("imagen"))
    } }
    unsafe fn soltar_lamina(&self, l: Lamina) { unsafe {
        self.dev.destroy_framebuffer(l.marco, None);
        self.dev.destroy_image_view(l.vista, None);
        self.dev.destroy_image(l.imagen, None);
        self.dev.free_memory(l.memoria, None);
    } }

    /* ---------------- la ventana ---------------- */
    pub fn revisar_ventana(&mut self) -> R<()> {
        let Some(v) = VENTANA.lock().unwrap_or_else(|e| e.into_inner()).take() else { return Ok(()) };
        self.soltar_ventana();
        self.nativa = v;
        Ok(())
    }
    /// Espera a que la gráfica termine con lo de REX y lo del núcleo.
    fn quieta(&self) { en_cola(|| unsafe { let _ = self.dev.queue_wait_idle(self.cola); }) }
    fn soltar_cadena(&mut self) -> Option<vk::SurfaceKHR> {
        let v = self.ventana.take()?;
        self.quieta();
        unsafe {
            for f in v.marcos { self.dev.destroy_framebuffer(f, None) }
            for x in v.vistas { self.dev.destroy_image_view(x, None) }
            for s in v.listas { self.dev.destroy_semaphore(s, None) }
            self.cad.destroy_swapchain(v.cadena, None);
        }
        Some(v.sup)
    }
    fn soltar_ventana(&mut self) {
        if let Some(s) = self.soltar_cadena() { unsafe { self.sup.destroy_surface(s, None) } }
        crate::grafica::soltar_nativa(std::mem::take(&mut self.nativa));
    }
    unsafe fn superficie(&self) -> R<vk::SurfaceKHR> { unsafe {
        #[cfg(target_os = "android")]
        return ash::khr::android_surface::Instance::new(&self._entrada, &self.ins).create_android_surface(&vk::AndroidSurfaceCreateInfoKHR::default().window(self.nativa as *mut _), None).map_err(mal("ventana"));
        // En las pruebas de Linux la «ventana» no se ve en ninguna parte.
        #[cfg(not(target_os = "android"))]
        ash::ext::headless_surface::Instance::new(&self._entrada, &self.ins).create_headless_surface(&vk::HeadlessSurfaceCreateInfoEXT::default(), None).map_err(mal("ventana"))
    } }
    /// Deja la ventana lista para una imagen del juego de w×h. false = ahora no hay ventana.
    unsafe fn preparar_ventana(&mut self, w: u32, h: u32, espera: bool) -> R<bool> { unsafe {
        if self.nativa == 0 { return Ok(false) }
        if self.ventana.as_ref().is_some_and(|v| (v.w, v.h, v.espera, v.grande) == (w, h, espera, escalar())) && !self.vieja { return Ok(true) }
        self.vieja = false;
        let sup = match self.soltar_cadena() { Some(s) => s, None => {
            let s = self.superficie()?;
            if !self.sup.get_physical_device_surface_support(self.gpu, self.familia, s).unwrap_or(false) { self.sup.destroy_surface(s, None); return Err("El Vulkan de este celular no puede mostrar imágenes".into()) }
            s
        } };
        let r = self.armar_cadena(sup, w, h, espera);
        if r.is_err() { self.soltar_cadena(); self.sup.destroy_surface(sup, None) }
        r.map(|_| true)
    } }
    unsafe fn armar_cadena(&mut self, sup: vk::SurfaceKHR, w: u32, h: u32, espera: bool) -> R<()> { unsafe {
        let c = self.sup.get_physical_device_surface_capabilities(self.gpu, sup).map_err(mal("ventana"))?;
        let formas = self.sup.get_physical_device_surface_formats(self.gpu, sup).map_err(mal("ventana"))?;
        let f = formas.iter().find(|f| f.format == COLOR).or(formas.iter().find(|f| f.format == vk::Format::B8G8R8A8_UNORM)).or(formas.first()).copied().ok_or("La ventana no acepta colores")?;
        let modos = self.sup.get_physical_device_surface_present_modes(self.gpu, sup).unwrap_or_default();
        // El paso lo marca el sonido: esperar también a la pantalla daría tirones. Con imágenes intermedias, sí.
        let modo = if !espera && modos.contains(&vk::PresentModeKHR::MAILBOX) { vk::PresentModeKHR::MAILBOX } else { vk::PresentModeKHR::FIFO };
        // La ventana, del tamaño del juego: Android la estira gratis. Más grande que la pantalla no vale la pena.
        // Con el escalado de REX, del tamaño de la pantalla.
        let (a, b) = (c.current_extent.width, c.current_extent.height);
        let libre = a == u32::MAX;
        // La pantalla acostada puede venir contada de pie.
        let ancho = if libre { w } else { a.max(b) };
        let cabe = libre || (CELULAR && w <= ancho && !escalar());
        let (w0, h0) = if cabe { (w, h) } else if CELULAR && a < b { (b, a) } else { (a, b) };
        let (w1, h1) = (w0.clamp(c.min_image_extent.width.max(1), c.max_image_extent.width.max(1)), h0.clamp(c.min_image_extent.height.max(1), c.max_image_extent.height.max(1)));
        let quiere = (c.min_image_count + 1).max(3);
        let giro = if c.supported_transforms.contains(vk::SurfaceTransformFlagsKHR::IDENTITY) { vk::SurfaceTransformFlagsKHR::IDENTITY } else { c.current_transform };
        let alfa = [vk::CompositeAlphaFlagsKHR::OPAQUE, vk::CompositeAlphaFlagsKHR::INHERIT].into_iter().find(|x| c.supported_composite_alpha.contains(*x)).unwrap_or(vk::CompositeAlphaFlagsKHR::OPAQUE);
        let i = vk::SwapchainCreateInfoKHR::default().surface(sup).min_image_count(if c.max_image_count > 0 { quiere.min(c.max_image_count) } else { quiere }).image_format(f.format).image_color_space(f.color_space)
            .image_extent(vk::Extent2D { width: w1, height: h1 }).image_array_layers(1).image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT).pre_transform(giro).composite_alpha(alfa).present_mode(modo).clipped(true);
        let cadena = self.cad.create_swapchain(&i, None).map_err(mal("ventana"))?;
        let pase = self.pase(f.format, true)?;
        // Se guarda ya: si algo de lo que sigue falla, `soltar_cadena` lo limpia.
        self.ventana = Some(Ventana { sup, cadena, vistas: vec![], marcos: vec![], listas: vec![], pase, w, h, espera, grande: escalar() });
        for im in self.cad.get_swapchain_images(cadena).map_err(mal("ventana"))? {
            let vi = self.vista(im, f.format)?;
            let v = self.ventana.as_mut().ok_or("")?;
            v.vistas.push(vi);
            v.marcos.push(self.dev.create_framebuffer(&vk::FramebufferCreateInfo::default().render_pass(pase).attachments(&[vi]).width(w1).height(h1).layers(1), None).map_err(mal("ventana"))?);
            v.listas.push(self.dev.create_semaphore(&vk::SemaphoreCreateInfo::default(), None).map_err(mal("ventana"))?);
        }
        self.tam = (w1, h1);
        crate::nucleo::apuntar(&format!("ventana Vulkan {w1}x{h1} de {a}x{b}, modo {}, colores {}", modo.as_raw(), f.format.as_raw()));
        Ok(())
    } }

    /* ---------------- pintar ---------------- */
    unsafe fn pintar(&mut self, cb: vk::CommandBuffer, fichas: vk::DescriptorPool, o: Obra, de: &[(vk::ImageView, bool)], a: Destino, d: Datos) -> R<()> { unsafe {
        let p = self.obra(o, a.pase)?;
        let l = [self.lay];
        let ds = self.dev.allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(fichas).set_layouts(&l)).map_err(mal("lecturas"))?[0];
        let i: Vec<_> = de.iter().map(|(v, duro)| [vk::DescriptorImageInfo::default().image_view(*v).sampler(if *duro { self.duro } else { self.suave }).image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)]).collect();
        let w: Vec<_> = i.iter().enumerate().map(|(n, i)| vk::WriteDescriptorSet::default().dst_set(ds).dst_binding(n as u32).descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER).image_info(i)).collect();
        self.dev.update_descriptor_sets(&w, &[]);
        let zona = vk::Rect2D { offset: vk::Offset2D::default(), extent: vk::Extent2D { width: a.w, height: a.h } };
        self.dev.cmd_begin_render_pass(cb, &vk::RenderPassBeginInfo::default().render_pass(a.pase).framebuffer(a.marco).render_area(zona), vk::SubpassContents::INLINE);
        self.dev.cmd_bind_pipeline(cb, vk::PipelineBindPoint::GRAPHICS, p);
        self.dev.cmd_bind_descriptor_sets(cb, vk::PipelineBindPoint::GRAPHICS, self.tubo, 0, &[ds], &[]);
        self.dev.cmd_set_viewport(cb, 0, &[vk::Viewport { x: 0.0, y: 0.0, width: a.w as f32, height: a.h as f32, min_depth: 0.0, max_depth: 1.0 }]);
        self.dev.cmd_set_scissor(cb, 0, &[zona]);
        let n = [d.u[0], d.u[1], d.u[2], d.u[3], d.v[0], d.v[1], d.v[2]].map(f32::to_le_bytes).concat();
        self.dev.cmd_push_constants(cb, self.tubo, vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT, 0, &n);
        self.dev.cmd_draw(cb, 3, 1, 0, 0);
        self.dev.cmd_end_render_pass(cb);
        Ok(())
    } }
    /// La imagen del núcleo (w×h) a `a`, con el repaso si está puesto.
    unsafe fn repasar(&mut self, cb: vk::CommandBuffer, fichas: vk::DescriptorPool, de: vk::ImageView, w: u32, h: u32, a: Destino) -> R<()> { unsafe {
        let ps = pasos(a.w > w || a.h > h);
        let datos = |a: Destino, v: [f32; 2]| Datos { u: [w as f32 / a.w as f32, h as f32 / a.h as f32, w as f32, h as f32], v: [v[0], v[1], 0.0] };
        let Some(fin) = ps.len().checked_sub(1) else { return self.pintar(cb, fichas, Obra::Copia, &[(de, false)], a, datos(a, [0.0; 2])) };
        if fin > 0 && (self.medio[0].w, self.medio[0].h) != (w, h) {
            self.soltar_medio();
            for i in 0..2 { self.medio[i] = self.lamina(COLOR, w, h)? }
        }
        let mut de = de;
        for (i, (p, v)) in ps.into_iter().enumerate() {
            let l = self.medio[i & 1];
            let a = if i == fin { a } else { self.en(l, COLOR)? };
            let o = match p { Paso::Bordes => Obra::Bordes, Paso::Punto => Obra::Punto, Paso::Escala => Obra::Escala };
            self.pintar(cb, fichas, o, &[(de, false)], a, datos(a, v))?;
            de = l.vista;
        }
        Ok(())
    } }
    fn soltar_medio(&mut self) {
        self.quieta();
        for l in std::mem::take(&mut self.medio) { unsafe { self.soltar_lamina(l) } }
    }
    unsafe fn empezar(&self, i: usize, k: usize) -> R<(vk::CommandBuffer, vk::DescriptorPool)> { unsafe {
        let f = [self.cerca[i][k]];
        self.dev.wait_for_fences(&f, true, 2_000_000_000).map_err(mal("no responde"))?;
        self.dev.reset_descriptor_pool(self.fichas[i][k], vk::DescriptorPoolResetFlags::empty()).map_err(mal("lecturas"))?;
        let cb = self.cb[i][k];
        self.dev.begin_command_buffer(cb, &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT)).map_err(mal("órdenes"))?;
        Ok((cb, self.fichas[i][k]))
    } }
    /// Que el núcleo haya acabado de pintar su imagen antes de leerla.
    unsafe fn leer_nucleo(&self, cb: vk::CommandBuffer, im: vk::Image, estado: vk::ImageLayout) { unsafe {
        let b = [vk::ImageMemoryBarrier::default().image(im).old_layout(estado).new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL).subresource_range(TODA)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE | vk::AccessFlags::TRANSFER_WRITE).dst_access_mask(vk::AccessFlags::SHADER_READ)];
        self.dev.cmd_pipeline_barrier(cb, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT | vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::FRAGMENT_SHADER, vk::DependencyFlags::empty(), &[], &[], &b);
    } }
    unsafe fn mandar(&mut self, i: usize, k: usize, cb: vk::CommandBuffer, entra: Option<vk::Semaphore>, sale: Option<vk::Semaphore>) -> R<()> { unsafe {
        self.dev.end_command_buffer(cb).map_err(mal("órdenes"))?;
        let (c, e, s) = ([cb], entra.map(|x| vec![x]).unwrap_or_default(), sale.map(|x| vec![x]).unwrap_or_default());
        let donde = vec![vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT; e.len()];
        let f = self.cerca[i][k];
        self.dev.reset_fences(&[f]).map_err(mal("esperas"))?;
        let v = [vk::SubmitInfo::default().command_buffers(&c).wait_semaphores(&e).wait_dst_stage_mask(&donde).signal_semaphores(&s)];
        let r = en_cola(|| self.dev.queue_submit(self.cola, &v, f));
        if r == Err(vk::Result::ERROR_DEVICE_LOST) { self.perdida = true }
        r.map_err(mal("no pude pintar"))
    } }
    /// Pide a la ventana dónde pintar. None = cambió; se rehace en el cuadro siguiente.
    unsafe fn tomar(&mut self, i: usize, k: usize) -> R<Option<(u32, Destino)>> { unsafe {
        let Some(v) = self.ventana.as_ref() else { return Ok(None) };
        match self.cad.acquire_next_image(v.cadena, 500_000_000, self.libre[i][k], vk::Fence::null()) {
            Ok((n, _)) => Ok(Some((n, Destino { marco: v.marcos[n as usize], pase: v.pase, w: self.tam.0, h: self.tam.1 }))),
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::TIMEOUT | vk::Result::NOT_READY) => { self.vieja = true; Ok(None) }
            Err(vk::Result::ERROR_SURFACE_LOST_KHR) => { if let Some(s) = self.soltar_cadena() { self.sup.destroy_surface(s, None) } Ok(None) }
            Err(e) => { if e == vk::Result::ERROR_DEVICE_LOST { self.perdida = true } Err(mal("ventana")(e)) }
        }
    } }
    unsafe fn enseñar(&mut self, n: u32, hora: i64) -> R<()> { unsafe {
        let Some(v) = self.ventana.as_ref() else { return Ok(()) };
        let (s, c, i) = ([v.listas[n as usize]], [v.cadena], [n]);
        let t = [vk::PresentTimeGOOGLE::default().desired_present_time(hora.max(0) as u64)];
        let mut h = vk::PresentTimesInfoGOOGLE::default().times(&t);
        let mut p = vk::PresentInfoKHR::default().wait_semaphores(&s).swapchains(&c).image_indices(&i);
        if self.con_hora && hora > 0 { p = p.push_next(&mut h) }
        match en_cola(|| self.cad.queue_present(self.cola, &p)) {
            // «Subóptima» es lo normal en Android con la pantalla girada.
            Ok(_) => {}
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR | vk::Result::ERROR_SURFACE_LOST_KHR) => self.vieja = true,
            Err(e) => { if e == vk::Result::ERROR_DEVICE_LOST { self.perdida = true } return Err(mal("no pude mostrar")(e)) }
        }
        Ok(())
    } }

    /// Lleva a la pantalla lo que el núcleo acaba de pintar.
    pub fn mostrar(&mut self, w: u32, h: u32) -> R<()> {
        let Some((vista, im, estado)) = *ULTIMA.lock().unwrap_or_else(|e| e.into_inner()) else { return Ok(()) };
        let i = TURNO.load(SeqCst) as usize;
        let r = unsafe { self.a_la_ventana(i, (vista, im, estado), w, h) };
        // Pase lo que pase, el núcleo sigue con la imagen siguiente.
        TURNO.store(((i + 1) % TANDA) as u32, SeqCst);
        r
    }
    unsafe fn a_la_ventana(&mut self, i: usize, (vista, im, estado): (vk::ImageView, vk::Image, vk::ImageLayout), w: u32, h: u32) -> R<()> { unsafe {
        let hz = MEDIAS.load(SeqCst) as i64;
        let hora = crate::nucleo::hora();
        // Apagadas, cámara rápida o en pausa: sin intermedias.
        let con = hz != 0 && hora != 0 && !self.sin_medias;
        if !self.preparar_ventana(w, h, con)? { return Ok(()) }
        if !con {
            if let Some(m) = self.medias.as_mut() { m.hay = false }
            self.hora = 0;
            let (cb, fi) = self.empezar(i, 0)?;
            let Some((n, a)) = self.tomar(i, 0)? else { let _ = self.dev.end_command_buffer(cb); return Ok(()) };
            self.leer_nucleo(cb, im, estado);
            self.repasar(cb, fi, vista, w, h, a)?;
            let s = self.ventana.as_ref().map(|v| v.listas[n as usize]);
            self.mandar(i, 0, cb, Some(self.libre[i][0]), s)?;
            crate::nucleo::esperar_hora();
            return self.enseñar(n, 0);
        }
        // Cuánto dura cada imagen del juego: hay juegos que alternan entre 60 y 30.
        let d = hora - std::mem::replace(&mut self.hora, hora);
        let seguida = (8_000_000..75_000_000).contains(&d);
        if !seguida { if let Some(m) = self.medias.as_mut() { m.hay = false } }
        self.ritmo = if seguida && (d - self.ritmo).abs() * 4 < self.ritmo { (self.ritmo * 7 + d) / 8 } else { d };
        let plan = plan(if seguida { self.ritmo as f64 * hz as f64 / 1e9 } else { 0.0 }, &mut self.fase);
        if let Err(e) = self.preparar_medias(w, h) { crate::nucleo::apuntar(&e); self.sin_medias = true; SIN_MEDIAS.store(true, SeqCst); return Ok(()) }
        let habia = self.medias.as_ref().is_some_and(|m| m.hay);
        for (k, &(t, tras)) in plan.iter().enumerate() {
            let (cb, fi) = self.empezar(i, k)?;
            if k == 0 { self.leer_nucleo(cb, im, estado); self.captar(cb, fi, vista, w, h)?; }
            // Sin ventana a mano, lo captado se manda igual: la imagen siguiente lo necesita.
            let Some((n, a)) = self.tomar(i, k)? else { return self.mandar(i, k, cb, None, None) };
            if t < 1.0 && habia { self.la_de_en_medio(cb, fi, a, t)? } else {
                let actual = self.medias.as_ref().map(|m| m.imagen[m.cual].vista).ok_or("")?;
                self.pintar(cb, fi, Obra::Copia, &[(actual, false)], a, Datos { u: [w as f32 / a.w as f32, h as f32 / a.h as f32, 0.0, 0.0], v: [0.0; 3] })?;
            }
            let s = self.ventana.as_ref().map(|v| v.listas[n as usize]);
            self.mandar(i, k, cb, Some(self.libre[i][k]), s)?;
            crate::nucleo::esperar_hora();
            self.enseñar(n, hora + (self.ritmo as f64 * tras) as i64)?;
            if k > 0 && habia { INVENTADAS.fetch_add(1, SeqCst); }
        }
        Ok(())
    } }

    /* ---------------- imágenes intermedias (los pasos están contados en medias.rs) ---------------- */
    unsafe fn preparar_medias(&mut self, w: u32, h: u32) -> R<()> { unsafe {
        if self.medias.as_ref().is_some_and(|m| (m.w, m.h) == (w, h)) { return Ok(()) }
        self.soltar_medias();
        let base = (w.max(h) as f32 / 256.0).max(1.0);
        let tam: [(u32, u32); NIVELES] = std::array::from_fn(|i| { let k = base * (1 << i) as f32; (((w as f32 / k).round() as u32).max(8), ((h as f32 / k).round() as u32).max(8)) });
        // Se guarda vacía primero: lo que alcance a crearse se suelta aunque algo falle.
        self.medias = Some(Medias { w: 0, h: 0, imagen: Default::default(), gris: Default::default(), mov: Default::default(), medio: Default::default(), cual: 0, hay: false });
        for i in 0..2 {
            let l = self.lamina(COLOR, w, h)?;
            if let Some(m) = self.medias.as_mut() { m.imagen[i] = l }
            for (n, t) in tam.iter().enumerate() {
                let g = self.lamina(GRIS, t.0, t.1)?;
                if let Some(m) = self.medias.as_mut() { m.gris[i][n] = g }
                let v = self.lamina(MOVER, t.0, t.1)?;
                if let Some(m) = self.medias.as_mut() { m.mov[i][n] = v }
            }
        }
        let l = self.lamina(MOVER, tam[0].0, tam[0].1)?;
        if let Some(m) = self.medias.as_mut() { m.medio = l; (m.w, m.h) = (w, h) }
        self.limpiar_movimiento()
    } }
    /// El primer cuadro lee movimientos que todavía nadie ha pintado: se dejan en cero.
    unsafe fn limpiar_movimiento(&mut self) -> R<()> { unsafe {
        let Some(m) = self.medias.as_ref() else { return Ok(()) };
        let l: Vec<_> = m.mov.iter().flatten().chain([&m.medio]).chain(m.gris.iter().flatten()).chain(&m.imagen).copied().collect();
        let i = TURNO.load(SeqCst) as usize;
        let (cb, _) = self.empezar(i, 0)?;
        for x in l {
            let b = [vk::ImageMemoryBarrier::default().image(x.imagen).old_layout(vk::ImageLayout::UNDEFINED).new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL).subresource_range(TODA)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_access_mask(vk::AccessFlags::SHADER_READ)];
            self.dev.cmd_pipeline_barrier(cb, vk::PipelineStageFlags::TOP_OF_PIPE, vk::PipelineStageFlags::FRAGMENT_SHADER, vk::DependencyFlags::empty(), &[], &[], &b);
        }
        self.mandar(i, 0, cb, None, None)
    } }
    fn soltar_medias(&mut self) {
        let Some(m) = self.medias.take() else { return };
        self.quieta();
        for l in m.imagen.into_iter().chain(m.gris.into_iter().flatten()).chain(m.mov.into_iter().flatten()).chain([m.medio]) { unsafe { self.soltar_lamina(l) } }
    }
    unsafe fn en(&mut self, l: Lamina, forma: vk::Format) -> R<Destino> { Ok(Destino { marco: l.marco, pase: unsafe { self.pase(forma, false)? }, w: l.w, h: l.h }) }
    /// Guarda la imagen nueva, con su nitidez, y mira cómo se movió todo desde la anterior.
    unsafe fn captar(&mut self, cb: vk::CommandBuffer, fi: vk::DescriptorPool, vista: vk::ImageView, w: u32, h: u32) -> R<()> { unsafe {
        let mut m = self.medias.take().ok_or("")?;
        let r = self.mirar(cb, fi, vista, w, h, &mut m);
        m.hay = r.is_ok();
        self.medias = Some(m);
        r
    } }
    unsafe fn mirar(&mut self, cb: vk::CommandBuffer, fi: vk::DescriptorPool, vista: vk::ImageView, w: u32, h: u32, m: &mut Medias) -> R<()> { unsafe {
        m.cual = 1 - m.cual;
        let (c, p) = (m.cual, 1 - m.cual);
        let a = self.en(m.imagen[c], COLOR)?;
        self.repasar(cb, fi, vista, w, h, a)?;
        for n in 0..NIVELES {
            let de = if n == 0 { m.imagen[c] } else { m.gris[c][n - 1] };
            let a = self.en(m.gris[c][n], GRIS)?;
            self.pintar(cb, fi, Obra::Gris, &[(de.vista, false)], a, Datos { u: [de.w as f32 / a.w as f32, de.h as f32 / a.h as f32, (n > 0) as u8 as f32, 0.0], v: [0.0; 3] })?;
        }
        if !m.hay { return Ok(()) }
        for (i, (este, otro, signo)) in [(c, p, -1.0), (p, c, 1.0)].into_iter().enumerate() {
            for n in (0..NIVELES).rev() {
                let g = if n + 1 < NIVELES { m.mov[i][n + 1] } else { m.mov[1 - i][0] };
                let a = self.en(m.mov[i][n], MOVER)?;
                self.pintar(cb, fi, Obra::Busca, &[(m.gris[este][n].vista, false), (m.gris[otro][n].vista, false), (g.vista, true)], a,
                    Datos { u: [(1 << n) as f32, if n + 1 == NIVELES { 1.0 } else if n == 0 { 2.0 } else { 0.0 }, signo, 0.0], v: [0.0; 3] })?;
            }
        }
        Ok(())
    } }
    /// La que va en la parte `t` del camino (0 = la anterior, 1 = la actual).
    unsafe fn la_de_en_medio(&mut self, cb: vk::CommandBuffer, fi: vk::DescriptorPool, a: Destino, t: f32) -> R<()> { unsafe {
        let m = self.medias.as_ref().ok_or("")?;
        let (c, p, medio) = (m.cual, 1 - m.cual, m.medio);
        let de = [(m.gris[p][0].vista, false), (m.gris[c][0].vista, false), (m.mov[0][0].vista, true), (m.mov[1][0].vista, true), (m.mov[0][2].vista, true)];
        let x = self.en(medio, MOVER)?;
        self.pintar(cb, fi, Obra::Centro, &de, x, Datos { u: [0.0; 4], v: [0.0, 0.0, t] })?;
        let m = self.medias.as_ref().ok_or("")?;
        let (p, c, g, w, h) = (m.imagen[1 - m.cual].vista, m.imagen[m.cual].vista, m.medio, m.w as f32, m.h as f32);
        self.pintar(cb, fi, Obra::Mezcla, &[(p, false), (c, false), (g.vista, true)], a, Datos { u: [w / a.w as f32, h / a.h as f32, w / g.w as f32, h / g.h as f32], v: [0.0, 0.0, t] })
    } }

    /* ---------------- fotos ---------------- */
    /// La imagen en RGB, de arriba a abajo (pruebas y miniaturas), tal como sale en la pantalla.
    pub fn foto_a(&mut self, w: u32, h: u32, ancho: u32, alto: u32) -> R<Vec<u8>> {
        let (vista, im, estado) = ULTIMA.lock().unwrap_or_else(|e| e.into_inner()).ok_or("Todavía no hay imagen")?;
        unsafe {
            let l = self.lamina(COLOR, ancho, alto)?;
            let i = TURNO.load(SeqCst) as usize;
            let r = (|| {
                let (cb, fi) = self.empezar(i, 0)?;
                self.leer_nucleo(cb, im, estado);
                let a = self.en(l, COLOR)?;
                self.repasar(cb, fi, vista, w, h, a)?;
                self.sacar(i, cb, l)
            })();
            self.quieta();
            self.soltar_lamina(l);
            r
        }
    }
    /// Para las pruebas: la imagen del medio entre las dos últimas.
    pub fn foto_del_medio(&mut self) -> R<Vec<u8>> {
        let (w, h) = self.medias.as_ref().filter(|m| m.hay).map(|m| (m.w, m.h)).ok_or("No hay dos imágenes seguidas")?;
        unsafe {
            let l = self.lamina(COLOR, w, h)?;
            let i = TURNO.load(SeqCst) as usize;
            let r = (|| { let (cb, fi) = self.empezar(i, 0)?; let a = self.en(l, COLOR)?; self.la_de_en_medio(cb, fi, a, 0.5)?; self.sacar(i, cb, l) })();
            self.quieta();
            self.soltar_lamina(l);
            r
        }
    }
    unsafe fn sacar(&mut self, i: usize, cb: vk::CommandBuffer, l: Lamina) -> R<Vec<u8>> { unsafe {
        let n = l.w as usize * l.h as usize * 4;
        let b = self.dev.create_buffer(&vk::BufferCreateInfo::default().size(n as u64).usage(vk::BufferUsageFlags::TRANSFER_DST), None).map_err(mal("foto"))?;
        let mem = self.memoria(self.dev.get_buffer_memory_requirements(b), vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT);
        let r = (|| {
            let mem = *mem.as_ref().map_err(|e| e.clone())?;
            self.dev.bind_buffer_memory(b, mem, 0).map_err(mal("foto"))?;
            let x = [vk::ImageMemoryBarrier::default().image(l.imagen).old_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL).new_layout(vk::ImageLayout::TRANSFER_SRC_OPTIMAL).subresource_range(TODA)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED).src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE).dst_access_mask(vk::AccessFlags::TRANSFER_READ)];
            self.dev.cmd_pipeline_barrier(cb, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT | vk::PipelineStageFlags::TRANSFER, vk::PipelineStageFlags::TRANSFER, vk::DependencyFlags::empty(), &[], &[], &x);
            let z = [vk::BufferImageCopy::default().image_subresource(vk::ImageSubresourceLayers::default().aspect_mask(vk::ImageAspectFlags::COLOR).layer_count(1)).image_extent(vk::Extent3D { width: l.w, height: l.h, depth: 1 })];
            self.dev.cmd_copy_image_to_buffer(cb, l.imagen, vk::ImageLayout::TRANSFER_SRC_OPTIMAL, b, &z);
            self.mandar(i, 0, cb, None, None)?;
            self.dev.wait_for_fences(&[self.cerca[i][0]], true, 5_000_000_000).map_err(mal("foto"))?;
            let d = self.dev.map_memory(mem, 0, n as u64, vk::MemoryMapFlags::empty()).map_err(mal("foto"))? as *const u8;
            let v = std::slice::from_raw_parts(d, n).chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
            self.dev.unmap_memory(mem);
            Ok(v)
        })();
        self.quieta();
        self.dev.destroy_buffer(b, None);
        if let Ok(m) = mem { self.dev.free_memory(m, None) }
        r
    } }
}
const TODA: vk::ImageSubresourceRange = vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 };

impl Drop for Vulkan {
    /// Va después de cerrar el núcleo: el aparato es de REX, y el núcleo ya soltó lo suyo.
    fn drop(&mut self) {
        MESA.store(0, SeqCst);
        *ULTIMA.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *ESPERA.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *COLA.0.lock().unwrap_or_else(|e| e.into_inner()) = false;
        unsafe { let _ = self.dev.device_wait_idle(); }
        self.soltar_medias();
        self.soltar_medio();
        self.soltar_ventana();
        unsafe {
            for (_, _, p) in self.obras.drain(..) { self.dev.destroy_pipeline(p, None) }
            for (_, _, p) in self.pases.drain(..) { self.dev.destroy_render_pass(p, None) }
            for x in self.cerca.iter().flatten() { self.dev.destroy_fence(*x, None) }
            for x in self.libre.iter().flatten() { self.dev.destroy_semaphore(*x, None) }
            for x in self.fichas.iter().flatten() { self.dev.destroy_descriptor_pool(*x, None) }
            self.dev.destroy_command_pool(self.ordenes, None);
            self.dev.destroy_pipeline_cache(self.cache, None);
            self.dev.destroy_pipeline_layout(self.tubo, None);
            self.dev.destroy_descriptor_set_layout(self.lay, None);
            self.dev.destroy_sampler(self.suave, None);
            self.dev.destroy_sampler(self.duro, None);
            if let Some(f) = self.trato.soltar { f() }
            self.dev.destroy_device(None);
            self.ins.destroy_instance(None);
            drop(Box::from_raw(self.mesa));
        }
    }
}
