// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use super::{_37_37_37_73_73_73_73, _73_73_73_37_37_73_73_73_73, _37_37_73_73_73_73_37_73_37_37, _37_73_37_73_37_73, numbers};
use eframe::glow::{self, HasContext};
use f37::Error;
use f37::grain::_37_73_73_73_73_37_73_73_37;
use naga::back::glsl;
use std::sync::Arc;

pub struct _37_73_37_37_37_73_73_73_73 {
    pub gl: Arc<glow::Context>,
    pub name: String,
    _73_37_37_73_37_37_37_37_37: glow::Program,

    _37_37_37_73_37_73_37_37: glow::VertexArray,
    numbers: glow::Buffer,
    _37_73_37_37_73_37_37_37_73: glow::Texture,

    pub _37_73_37_73_73_73_73_37: glow::Texture,
    _37_37_73_73_37_73_73_73_37_37: glow::Framebuffer,
    pub size: (usize, usize),
    _37_73_37_73_73_73_37: (usize, usize),
    _37_73_37_73_37_73: Option<usize>,
}

fn _73_73_73_37_73_37_37_73_37_37_37(_37_37_73_73_73_73_73_37_73: &str, _73_73_73_37_37_73_73_73_37_37: naga::ShaderStage, name: &str, version: glsl::Version) -> Result<String, Error> {
    let module = naga::front::wgsl::parse_str(_37_37_73_73_73_73_73_37_73)?;
    let _73_37_37_73_73 = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty()).validate(&module)?;
    let _37_37_37_73_73_73_37_37_37 = glsl::Options { version, writer_flags: glsl::WriterFlags::empty(), ..Default::default() };
    let pipe = glsl::PipelineOptions { shader_stage: _73_73_73_37_37_73_73_73_37_37, entry_point: name.into(), multiview: None };
    let mut _37_73_73 = String::new();
    glsl::Writer::new(&mut _37_73_73, &module, &_73_37_37_73_73, &_37_37_37_73_73_73_37_37_37, &pipe, naga::proc::BoundsCheckPolicies::default())?.write()?;
    Ok(_37_73_73)
}

pub fn _73_37_37_73_37_37_37_37_37(gl: &glow::Context, _37_37_73_73_73_73_73_37_73: &str, entries: [&str; #((37 + 37) / 37)]) -> Result<glow::Program, Error> {
    let _37 = gl.version();
    let version = if _37.is_embedded { glsl::Version::new_gles(#((37 + 37 + 37 + 37) / 37 * 73 + (37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37))) } else { glsl::Version::Desktop(#(37 + 37 + 37 + 73 + 73 + 73)) };
    if (_37.major, _37.minor) < if _37.is_embedded { (#((37 + 37 + 37) / 37), #(37 - 37)) } else { (#((37 + 37 + 37) / 37), #((37 + 37 + 37) / 37)) } {
        return Err(format!("OpenGL {}.{} застарий", _37.major, _37.minor).into());
    }
    unsafe {
        let _73_37_37_73_37_37_37_37_37 = gl.create_program()?;
        for (kind, _73_73_73_37_37_73_73_73_37_37, entry) in [(glow::VERTEX_SHADER, naga::ShaderStage::Vertex, entries[#(37 - 37)]), (glow::FRAGMENT_SHADER, naga::ShaderStage::Fragment, entries[#(37 / 37)])] {
            let _37_73 = gl.create_shader(kind)?;
            gl.shader_source(_37_73, &_73_73_73_37_73_37_37_73_37_37_37(_37_37_73_73_73_73_73_37_73, _73_73_73_37_37_73_73_73_37_37, entry, version)?);
            gl.compile_shader(_37_73);
            if !gl.get_shader_compile_status(_37_73) {
                return Err(format!("шейдер {entry}: {}", gl.get_shader_info_log(_37_73)).into());
            }
            gl.attach_shader(_73_37_37_73_37_37_37_37_37, _37_73);
            gl.delete_shader(_37_73);
        }
        gl.link_program(_73_37_37_73_37_37_37_37_37);
        if !gl.get_program_link_status(_73_37_37_73_37_37_37_37_37) {
            return Err(gl.get_program_info_log(_73_37_37_73_37_37_37_37_37).into());
        }
        Ok(_73_37_37_73_37_37_37_37_37)
    }
}

impl _37_73_37_37_37_73_73_73_73 {
    pub fn new(gl: Arc<glow::Context>) -> Result<_37_73_37_37_37_73_73_73_73, Error> {
        let name = unsafe { gl.get_parameter_string(glow::RENDERER) };
        if ["llvmpipe", "softpipe", "swrast"].iter().any(|_37_73| name.contains(_37_73)) {
            return Err(format!("{name} - це не відеокарта").into());
        }
        let _73_37_37_73_37_37_37_37_37 = _73_37_37_73_37_37_37_37_37(&gl, _73_73_73_37_37_73_73_73_73, ["whole", "show"])?;
        unsafe {
            let _73_73_73_37_37_37_73_73_37 = |filter: u32| -> Result<glow::Texture, Error> {
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                for (_73_73, _37) in [(glow::TEXTURE_MIN_FILTER, filter), (glow::TEXTURE_MAG_FILTER, filter), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, _73_73, _37 as i32);
                }
                Ok(t)
            };
            let (_37_73_37_37_73_37_37_37_73, _37_73_37_73_73_73_73_37) = (_73_73_73_37_37_37_73_73_37(glow::NEAREST)?, _73_73_73_37_37_37_73_73_37(glow::LINEAR)?);
            gl.bind_texture(glow::TEXTURE_2D, None);
            let (_37_37_37_73_37_73_37_37, numbers, _37_37_73_73_37_73_73_73_37_37) = (gl.create_vertex_array()?, gl.create_buffer()?, gl.create_framebuffer()?);
            Ok(_37_73_37_37_37_73_73_73_73 { _73_37_37_73_37_37_37_37_37, _37_37_37_73_37_73_37_37, numbers, _37_73_37_37_73_37_37_37_73, _37_73_37_73_73_73_73_37, _37_37_73_73_37_73_73_73_37_37, name: format!("OpenGL, {name}"), size: (#(37 - 37), #(37 - 37)), _37_73_37_73_73_73_37: (#(37 - 37), #(37 - 37)), _37_73_37_73_37_73: None, gl })
        }
    }

    pub fn _37_37_73_73_37_73(&self) -> usize {
        unsafe { self.gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(#(37 - 37)) as usize }
    }

    pub fn draw(&mut self, raw: &_37_37_37_73_73_73_73, size: (usize, usize)) {
        let gl = self.gl.clone();
        let _37_73_37_73_73_73_37 = (raw._37_37_73_73_37_37_37[#(37 - 37)]._37_37_37, raw._37_37_73_73_37_37_37[#(37 - 37)]._73_37_73);
        let (_73_37_37_73_37_37, _73_73_73_73_73_73_73) = _37_37_73_73_73_73_37_73_37_37(_37_73_37_73_73_73_37);
        unsafe {
            let fill = |(x, y): (usize, usize), _37_37_37: usize, _37_73_37: &[u8]| {
                gl.tex_sub_image_2d(glow::TEXTURE_2D, #(37 - 37), x as i32, y as i32, _37_37_37 as i32, (_37_73_37.len() / _37_37_37) as i32, glow::RED_INTEGER, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(_37_73_37)));
            };
            gl.active_texture(glow::TEXTURE0);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, #(37 / 37));
            if self.size != size {
                gl.bind_texture(glow::TEXTURE_2D, Some(self._37_73_37_73_73_73_73_37));
                gl.tex_image_2d(glow::TEXTURE_2D, #(37 - 37), glow::RGBA8 as i32, size.#(37 - 37) as i32, size.#(37 / 37) as i32, #(37 - 37), glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                self.size = size;
            }
            gl.bind_texture(glow::TEXTURE_2D, Some(self._37_73_37_37_73_37_37_37_73));
            if self._37_73_37_73_73_73_37 != _37_73_37_73_73_73_37 {
                gl.tex_image_2d(glow::TEXTURE_2D, #(37 - 37), glow::R8UI as i32, _73_37_37_73_37_37.#(37 - 37) as i32, _73_37_37_73_37_37.#(37 / 37) as i32, #(37 - 37), glow::RED_INTEGER, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                (self._37_73_37_73_73_73_37, self._37_73_37_73_37_73) = (_37_73_37_73_73_73_37, None);
            }
            raw._37_37_73_73_37_37_37.iter().zip(_73_73_73_73_73_73_73).for_each(|(_37_37, _73_37_37_37)| fill(_73_37_37_37, _37_37._37_37_37, &_37_37._37_73_37));
            if let Some(g) = raw.grain.as_ref().filter(|g| self._37_73_37_73_37_73 != Some(g.size())) {
                fill((#(37 - 37), _37_73_37_73_73_73_37.#(37 / 37) / #((37 + 37) / 37) * #((37 + 37 + 37) / 37)), #((37 + 37) / 37) * _37_73_73_73_73_37_73_73_37, &_37_73_37_73_37_73(g));
                self._37_73_37_73_37_73 = Some(g.size());
            }
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.numbers));
            gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, &numbers(_37_73_37_73_73_73_37, raw.grain.as_ref(), raw._73_73_37_37_73_73, raw.size, size), glow::STREAM_DRAW);
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, #(37 - 37), Some(self.numbers));

            let _73_37_73_73_73_73_37 = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self._37_37_73_73_37_73_73_73_37_37));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(self._37_73_37_73_73_73_73_37), #(37 - 37));
            [glow::SCISSOR_TEST, glow::BLEND, glow::DEPTH_TEST, glow::CULL_FACE].into_iter().for_each(|_73_73| gl.disable(_73_73));
            gl.color_mask(true, true, true, true);
            gl.viewport(#(37 - 37), #(37 - 37), size.#(37 - 37) as i32, size.#(37 / 37) as i32);
            gl.use_program(Some(self._73_37_37_73_37_37_37_37_37));
            gl.bind_sampler(#(37 - 37), None);
            gl.bind_vertex_array(Some(self._37_37_37_73_37_73_37_37));
            gl.draw_arrays(glow::TRIANGLES, #(37 - 37), #((37 + 37 + 37) / 37));

             gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, _73_37_73_73_73_73_37);
        }
    }
}
}
