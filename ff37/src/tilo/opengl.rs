// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use super::{_37_73_37_37_73_37_37_73_73_37, _73_73_73_73_37_73_37_73_37_37, _37_73_37_37_37_73_37_73_73_37, _37_73_37_37_37_37_37_73, back, _37_73_37_37_73_73_73_37, _73_37_73_37_73_37_73_73_37};
use crate::vidiakha::_37_73_37_37_73_73_37_37_37;
use eframe::egui;
use eframe::glow::{self, HasContext};
use f37::Error;
use f37::solid::draw::{_73_73_37_73_37_73_37, Vertex, _37_73_73_73_73_37_37_37};
use f37::solid::{_73_73_73_73_73_73_37_37, _73_37_73_73_73_37, Wrap};
use std::sync::Arc;

pub struct _73_73_37_73_73_73_37_73 {
    gl: Arc<glow::Context>,
    _37_73_37_37_73_73_37_37_37: glow::Program,
    shape: glow::VertexArray,
    _37_37_37_73_37_73_37_37: [glow::Buffer; #((37 + 37 + 37) / 37)],

    _37_73_37_37_37_37_73: Vec<glow::Texture>,
    _37_37_73_37_37_37_37_37_37_73: Vec<glow::Sampler>,

    _37_37_73_37_73_73_37: glow::Framebuffer,
    layers: [glow::Renderbuffer; #((37 + 37) / 37)],
    _37_73_37_73: glow::Framebuffer,
    pub _73_73_73: glow::Texture,
    size: (usize, usize),
    id: Option<egui::TextureId>,
}

impl _73_73_37_73_73_73_37_73 {
    pub fn new(_37_73: &_73_73_37_73_37_73_37, gl: Arc<glow::Context>) -> Result<_73_73_37_73_73_73_37_73, Error> {
        _37_73_37_37_73_73_73_37(_37_73, #(37 / 37) << #(37 - (73 - 37) / ((37 + 37 + 37 + 37) / 37) + 37 / 37 + 37 / 37))?;
        let _37_73_37_37_73_73_37_37_37 = _37_73_37_37_73_73_37_37_37(&gl, _37_73_37_37_37_73_37_73_73_37, ["stand", "shine"])?;
        unsafe {
            let _73_73_73_73_73_37 = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as usize;
            let shape = gl.create_vertex_array()?;
            let _37_37_37_73_37_73_37_37 = [gl.create_buffer()?, gl.create_buffer()?, gl.create_buffer()?];
            gl.bind_vertex_array(Some(shape));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(_37_37_37_73_37_73_37_37[#(37 - 37)]));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, Vertex::bytes(&_37_73._37_73_73_37_73_37_73_37_37), glow::STATIC_DRAW);
            for (i, _73_37, kind, from) in [(#(37 - 37), #((37 + 37 + 37) / 37), glow::FLOAT, #(37 - 37)), (#(37 / 37), #((37 + 37 + 37) / 37), glow::FLOAT, #((73 - 37) / ((37 + 37 + 37) / 37))), (#((37 + 37) / 37), #((37 + 37) / 37), glow::FLOAT, #((37 * 73 - 37) / (37 + 37 + 37))), (#((37 + 37 + 37) / 37), #((37 + 37 + 37 + 37) / 37), glow::UNSIGNED_BYTE, #(37 - (37 + 37 + 37 + 37 + 37) / 37))] {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, _73_37, kind, kind != glow::FLOAT, size_of::<Vertex>() as i32, from);
            }
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(_37_37_37_73_37_73_37_37[#(37 / 37)]));
            let _73_37_37_73_73_73_37_37: Vec<u8> = _37_73._73_37_37_73_73_73_37_37.iter().flat_map(|c| c.to_ne_bytes()).collect();
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &_73_37_37_73_73_73_37_37, glow::STATIC_DRAW);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);

            gl.active_texture(glow::TEXTURE0);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, #(37 / 37));
            let _73_37_73_37_73_73_37_37 = |all: &[_73_37_73_73_73_37]| -> Result<glow::Texture, Error> {
                let all = &all[all.iter().position(|_73| _73._73_73.max(_73._37_37_73) <= _73_73_73_73_73_37).unwrap_or(all.len() - #(37 / 37))..];
                let t = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, all.len() as i32 - #(37 / 37));
                for (i, _73) in all.iter().enumerate() {
                    gl.tex_image_2d(glow::TEXTURE_2D, i as i32, glow::SRGB8_ALPHA8 as i32, _73._73_73 as i32, _73._37_37_73 as i32, #(37 - 37), glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&_73._73_37_37_37_73_37_73_37)));
                }
                Ok(t)
            };
            let _37_73_73_37_73_73_73_73_37_73 = _73_37_73_73_73_37 { _73_73: #(37 / 37), _37_37_73: #(37 / 37), _73_37_37_37_73_37_73_37: vec![#(73 + 73 + 73 + 73 - 37); #((37 + 37 + 37 + 37) / 37)] };
            let _37_73_37_37_37_37_73 = _37_73._37_73_37_37_37_37_73.iter().map(|_73| _73_37_73_37_73_73_37_37(_73)).chain([_73_37_73_37_73_73_37_37(&[_37_73_73_37_73_73_73_73_37_73])]).collect::<Result<_, _>>()?;
            let _37_73_37_37_37_73_73_73_37_73 = |_73_73: [Wrap; #((37 + 37) / 37)]| -> Result<glow::Sampler, Error> {
                let _37_37_37 = gl.create_sampler()?;
                let _37_37_73_37_37 = |_73_73: Wrap| match _73_73 {
                    Wrap::Repeat => glow::REPEAT,
                    Wrap::_73_73_37_37_37_73_37_73_37_37 => glow::MIRRORED_REPEAT,
                    Wrap::_73_73_73_37_73_37_37_73_37_37 => glow::CLAMP_TO_EDGE,
                };
                for (_73_37, _37) in [(glow::TEXTURE_WRAP_S, _37_37_73_37_37(_73_73[#(37 - 37)])), (glow::TEXTURE_WRAP_T, _37_37_73_37_37(_73_73[#(37 / 37)])), (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR)] {
                    gl.sampler_parameter_i32(_37_37_37, _73_37, _37 as i32);
                }
                Ok(_37_37_37)
            };
            let _37_37_73_37_37_37_37_37_37_73 = _37_73.parts.iter().map(|_73| _37_73_37_37_37_73_73_73_37_73(_73._73_73_37_37_73_37_37_37.wrap)).collect::<Result<_, _>>()?;
            let _73_73_73 = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(_73_73_73));
            for (_37_37_37, _37) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, _37_37_37, _37 as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            let _37_37_37_37 = _73_73_37_73_73_73_37_73 {
                _37_73_37_37_73_73_37_37_37, shape, _37_37_37_73_37_73_37_37, _37_73_37_37_37_37_73, _37_37_73_37_37_37_37_37_37_73, _73_73_73,
                _37_37_73_37_73_73_37: gl.create_framebuffer()?,
                layers: [gl.create_renderbuffer()?, gl.create_renderbuffer()?],
                _37_73_37_73: gl.create_framebuffer()?,
                size: (#(37 - 37), #(37 - 37)),
                id: None,
                gl: gl.clone(),
            };
            match gl.get_error() {
                glow::NO_ERROR => Ok(_37_37_37_37),
                _73_37 => Err(format!("OpenGL: помилка {_73_37:#x}").into()),
            }
        }
    }

    pub fn show(&mut self, _37_73: &_73_73_37_73_37_73_37, _37: &_37_73_73_73_73_37_37_37, size: (usize, usize), _37_37_37_37_37_73_37_37: bool, frame: &mut eframe::Frame) -> Option<egui::TextureId> {
        if !_37_37_37_37_37_73_37_37 || self.size != size {
            self.draw(_37_73, _37, size);
        }
        Some(*self.id.get_or_insert_with(|| frame.register_native_glow_texture(self._73_73_73)))
    }

    pub fn draw(&mut self, _37_73: &_73_73_37_73_37_73_37, _37: &_37_73_73_73_73_37_37_37, size: (usize, usize)) {
        let gl = &self.gl;
        let (_73_73, _37_37_73) = (size.#(37 - 37) as i32, size.#(37 / 37) as i32);
        let c = _37._73_37_37_73_37_73_37_37_73_37(_37_73, size.#(37 - 37), size.#(37 / 37));

         let _37_73_37 = std::array::from_fn(|i| match i % #((37 + 37 + 37 + 37) / 37) {
            #(37 / 37) => -c._73_73_37_73_73_73_37[i],
            #((37 + 37) / 37) => #((37 + 37) / 37, 37 - 37) * c._73_73_37_73_73_73_37[i] - c._73_73_37_73_73_73_37[i + #(37 / 37)],
            _ => c._73_73_37_73_73_73_37[i],
        });
        unsafe {
            let _73_73_73_37_73_37_37 = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            if self.size != size {
                self.size = size;
                gl.bind_texture(glow::TEXTURE_2D, Some(self._73_73_73));
                gl.tex_image_2d(glow::TEXTURE_2D, #(37 - 37), glow::RGBA8 as i32, _73_73, _37_37_73, #(37 - 37), glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self._37_73_37_73));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(self._73_73_73), #(37 - 37));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self._37_37_73_37_73_73_37));
                for (b, kind, _73_37_73) in [(self.layers[#(37 - 37)], glow::RGBA8, glow::COLOR_ATTACHMENT0), (self.layers[#(37 / 37)], glow::DEPTH_COMPONENT24, glow::DEPTH_ATTACHMENT)] {
                    gl.bind_renderbuffer(glow::RENDERBUFFER, Some(b));
                    gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, _73_73_73_73_37_73_37_73_37_37 as i32, kind, _73_73, _37_37_73);
                    gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, _73_37_73, glow::RENDERBUFFER, Some(b));
                }
                gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self._37_37_73_37_73_73_37));
            [glow::SCISSOR_TEST, glow::BLEND, glow::CULL_FACE, glow::STENCIL_TEST, glow::FRAMEBUFFER_SRGB].into_iter().for_each(|_37_37_37| gl.disable(_37_37_37));
            [glow::DEPTH_TEST, glow::MULTISAMPLE].into_iter().for_each(|_37_37_37| gl.enable(_37_37_37));
            gl.color_mask(true, true, true, true);
            gl.depth_mask(true);
            gl.depth_func(glow::LESS);

             gl.front_face(glow::CW);
            gl.viewport(#(37 - 37), #(37 - 37), _73_73, _37_37_73);
            let [r, g, b] = back();
            gl.clear_color(r, g, b, #(37 / 37, 37 - 37));
            gl.clear_depth_f32(#(37 / 37, 37 - 37));
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(self._37_73_37_37_73_73_37_37_37));
            gl.bind_vertex_array(Some(self.shape));
            gl.active_texture(glow::TEXTURE0);
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self._37_37_37_73_37_73_37_37[#((37 + 37) / 37)]));
            gl.buffer_data_u8_slice(glow::UNIFORM_BUFFER, &_73_37_73_37_73_37_73_73_37(_37_73, &c, _37_73_37), glow::STREAM_DRAW);
            for (i, _73) in _37_73.parts.iter().enumerate() {
                if _73._73_73_37_37_73_37_37_37._73_73_37_37_73_73_37 == _73_73_73_73_73_73_37_37::_37_73_37_73_37_37_37_37_37 {
                    gl.enable(glow::BLEND);
                    gl.depth_mask(false);
                }
                gl.bind_buffer_range(glow::UNIFORM_BUFFER, #(37 - 37), Some(self._37_37_37_73_37_73_37_37[#((37 + 37) / 37)]), (i * _37_73_37_37_37_37_37_73) as i32, _37_73_37_37_73_37_37_73_73_37 as i32);
                gl.bind_texture(glow::TEXTURE_2D, Some(self._37_73_37_37_37_37_73[_73._73_73_37_37_73_37_37_37._73_37_73_37_73_73_37_37.unwrap_or(_37_73._37_73_37_37_37_37_73.len())]));
                gl.bind_sampler(#(37 - 37), Some(self._37_37_73_37_37_37_37_37_37_73[i]));
                gl.draw_elements(glow::TRIANGLES, (_73._73_37_73_37 - _73.from) as i32, glow::UNSIGNED_INT, _73.from as i32 * #((37 + 37 + 37 + 37) / 37));
            }
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(self._37_37_73_37_73_73_37));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(self._37_73_37_73));
            gl.blit_framebuffer(#(37 - 37), #(37 - 37), _73_73, _37_37_73, #(37 - 37), #(37 - 37), _73_73, _37_37_73, glow::COLOR_BUFFER_BIT, glow::NEAREST);

             gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(true);
            gl.front_face(glow::CCW);
            gl.bind_sampler(#(37 - 37), None);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_buffer(glow::UNIFORM_BUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, _73_73_73_37_73_37_37);
        }
    }

    pub fn close(&mut self) {
        let gl = &self.gl;
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, Some(self._73_73_73));
            gl.tex_image_2d(glow::TEXTURE_2D, #(37 - 37), glow::RGBA8 as i32, #(37 / 37), #(37 / 37), #(37 - 37), glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.delete_program(self._37_73_37_37_73_73_37_37_37);
            gl.delete_vertex_array(self.shape);
            self._37_37_37_73_37_73_37_37.iter().for_each(|b| gl.delete_buffer(*b));
            self._37_73_37_37_37_37_73.drain(..).for_each(|t| gl.delete_texture(t));
            self._37_37_73_37_37_37_37_37_37_73.drain(..).for_each(|_37_37_37| gl.delete_sampler(_37_37_37));
            [self._37_37_73_37_73_73_37, self._37_73_37_73].into_iter().for_each(|_73_37_37_37| gl.delete_framebuffer(_73_37_37_37));
            self.layers.iter().for_each(|b| gl.delete_renderbuffer(*b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{_73_73_73_73_73_73_37_73_73_37, _73_73_37_37_73_37_73_37};
    use super::*;
    use glutin::api::egl::{context::PossiblyCurrentContext, device::Device, display::Display};
    use glutin::config::{ConfigSurfaceTypes, ConfigTemplateBuilder};
    use glutin::context::{ContextApi, ContextAttributesBuilder, Version};
    use glutin::display::GlDisplay;

    fn _37_37_73_73_73_37_73_37_37_37() -> Option<(PossiblyCurrentContext, Arc<glow::Context>)> {
        Device::query_devices().ok()?.find_map(|_73_37_37| unsafe {
            let _73_37_37 = Display::with_device(&_73_37_37, None).ok()?;
            let any = ConfigTemplateBuilder::new().with_surface_type(ConfigSurfaceTypes::empty()).build();
            let c = _73_37_37.find_configs(any).ok()?.next()?;
            let _37_73_73_73 = ContextAttributesBuilder::new().with_context_api(ContextApi::OpenGl(Some(Version::new(#((37 + 37 + 37) / 37), #((37 + 37 + 37) / 37))))).build(None);
            let c = _73_37_37.create_context(&c, &_37_73_73_73).ok()?.make_current_surfaceless().ok()?;
            let gl = glow::Context::from_loader_function_cstr(|_73_37| _73_37_37.get_proc_address(_73_37));
            eprintln!("{}", gl.get_parameter_string(glow::RENDERER));
            Some((c, Arc::new(gl)))
        })
    }

    #[test]
    fn _73_37_73_37_37_37_37_37_37_73_37() {
        crate::vidiakha::_37_73_37_37_37_37_73_37_37(_37_37_73_37_37_37_37_73_37_73);
    }

    fn _37_37_73_37_37_37_37_73_37_73() {
        let Some((_37_73_73_37_73_73_37_73_73_37_37, gl)) = _37_37_73_73_73_37_73_37_37_37() else { return eprintln!("OpenGL без вікна тут нема, перевіряти нічого") };
        let (_37_73, _37_37_73_37_73_73_73_37_73_37) = _73_73_37_37_73_37_73_37();
        let mut _37_37_37_37 = _73_73_37_73_73_73_37_73::new(&_37_73, gl.clone()).unwrap();
        let (_73_73, _37_37_73) = (#((37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37) * 73 + 37 + (37 + 37 * 37) / (37 + 37)), #((73 - 37) / ((37 + 37 + 37) / 37) * 37 + 73 - 37));
        for (_37_37_37, _37) in _37_37_73_37_73_73_73_37_73_37.iter().enumerate() {
            _37_37_37_37.draw(&_37_73, _37, (_73_73, _37_37_73));
            let mut _37_37_37_37_37_37_37_37 = vec![#(37 - 37); _73_73 * _37_37_73 * #((37 + 37 + 37 + 37) / 37)];
            unsafe {
                gl.bind_texture(glow::TEXTURE_2D, Some(_37_37_37_37._73_73_73));
                gl.get_tex_image(glow::TEXTURE_2D, #(37 - 37), glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut _37_37_37_37_37_37_37_37)));
                assert_eq!(gl.get_error(), glow::NO_ERROR);
            }
            let _37_37_37_37_37_37_37_37: Vec<u8> = _37_37_37_37_37_37_37_37.chunks_exact(#((37 + 37 + 37 + 37) / 37)).flat_map(|_73| [_73[#(37 - 37)], _73[#(37 / 37)], _73[#((37 + 37) / 37)]]).collect();
            _73_73_73_73_73_73_37_73_73_37("opengl", _37_37_37, &_37_37_37_37_37_37_37_37, &_37_73, _37, (_73_73, _37_37_73));
        }
        _37_37_37_37.close();
    }
}
}
