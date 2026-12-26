// Освячено `37bless`: чисел, крім 37 і 73, тут немає.

f37_macro::святе! {
use super::{_73_37_37_73_37_37_37_37_73_37, _73_73_37_37_37_37_73_37_37_37, _37_73_73_37_73_37_37_37_73_37, _73_37_37_73_73_73_73_73, back, _37_73_37_37_37_73_73_37, _37_37_73_73_73_37_37_73_37};
use crate::vidiakha::_37_73_37_73_73_37_37_37_73;
use eframe::{egui, egui_wgpu, wgpu};
use f37::Error;
use f37::solid::draw::{_73_37_37_37_73_73_37_37, Vertex, _37_37_73_73_73_37_73_37};
use f37::solid::{_37_37_73_37_73_37_37_37, _73_37_73_73_73_37, Wrap};
use wgpu::util::DeviceExt;

const _73_73_73_37_37_73_73_37_37_73: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub struct _73_37_73_73_37_37_37_73 {
    _37_37_73_37_37_37_37_73: egui_wgpu::RenderState,
    _73_73_37_37_73_37_37_73_37: _73_37_73_37_37_73_37_73,
    _37_73_37_73_73_73_73_37: Option<(egui::TextureId, _37_37_73_73_37_73_73_37_37)>,
}

pub struct _73_37_73_37_37_73_37_73 {
    device: wgpu::Device,
    queue: wgpu::Queue,
    solid: wgpu::RenderPipeline,
    clear: wgpu::RenderPipeline,
    _37_73_37_73_37_73_37_37_37: wgpu::Buffer,
    _37_37_37_73_37_73_37_37: wgpu::Buffer,
    _37_37_73_73_73_37_37_73_37: wgpu::Buffer,

    _73_73_73_37_73_37_73_37_37: Vec<wgpu::BindGroup>,
}

pub struct _37_37_73_73_37_73_73_37_37 {
    size: (usize, usize),
    _37_73_37_37_37_73_37: wgpu::TextureView,
    _73_73_37_73_73: wgpu::TextureView,
    pub _37_73_73: wgpu::Texture,
}

impl _73_37_73_73_37_37_37_73 {
    pub fn new(_37_73: &_73_37_37_37_73_73_37_37, _37_37_73_37_37_37_37_73: egui_wgpu::RenderState) -> Result<_73_37_73_73_37_37_37_73, Error> {
        let _73_73_37_37_73_37_37_73_37 = _73_37_73_37_37_73_37_73::new(_37_73, _37_37_73_37_37_37_37_73.device.clone(), _37_37_73_37_37_37_37_73.queue.clone())?;
        Ok(_73_37_73_73_37_37_37_73 { _37_37_73_37_37_37_37_73, _73_73_37_37_73_37_37_73_37, _37_73_37_73_73_73_73_37: None })
    }

    pub fn show(&mut self, _37_73: &_73_37_37_37_73_73_37_37, _37: &_37_37_73_73_73_37_73_37, size: (usize, usize), _37_73_37_73_37_73_37_37: bool) -> Option<egui::TextureId> {
        if self._37_73_37_73_73_73_73_37.as_ref().is_none_or(|c| c.#(37 / 37).size != size) {
            self._37_37_73_37_37_37();
            let c = self._73_73_37_37_73_37_37_73_37._37_73_37_73_73_73_73_37(size);
            let id = self._37_37_73_37_37_37_37_73.renderer.write().register_native_texture(&self._37_37_73_37_37_37_37_73.device, &c._37_73_73.create_view(&Default::default()), wgpu::FilterMode::Linear);
            self._37_73_37_73_73_73_73_37 = Some((id, c));
        } else if _37_73_37_73_37_73_37_37 {
            return self._37_73_37_73_73_73_73_37.as_ref().map(|c| c.#(37 - 37));
        }
        let (id, c) = self._37_73_37_73_73_73_73_37.as_ref()?;
        self._73_73_37_37_73_37_37_73_37.draw(_37_73, _37, c);
        Some(*id)
    }

    pub fn _37_37_73_37_37_37(&mut self) {
        if let Some((id, _)) = self._37_73_37_73_73_73_73_37.take() {
            self._37_37_73_37_37_37_37_73.renderer.write().free_texture(&id);
        }
    }
}

impl _73_37_73_37_37_73_37_73 {
    pub fn new(_37_73: &_73_37_37_37_73_73_37_37, device: wgpu::Device, queue: wgpu::Queue) -> Result<_73_37_73_37_37_73_37_73, Error> {
        _37_73_37_37_37_73_73_37(_37_73, device.limits().max_buffer_size)?;

         let (_37_37_37_73_73_37_73_37_37_73, _37_73_37_73_73_73_37) = (device.push_error_scope(wgpu::ErrorFilter::Validation), device.push_error_scope(wgpu::ErrorFilter::OutOfMemory));
        let _37_37_73_73_73_73_73_37_73 = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("tilo"), source: wgpu::ShaderSource::Wgsl(_37_73_73_37_73_37_37_37_73_37.into()) });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty, count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(#(37 - 37), wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
                entry(#(37 / 37), wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
                entry(#((37 + 37) / 37), wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let _73_37_37_73_37_37 = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], ..Default::default() });
        let _37_73_37_73_37_73_73_37_37_37 = |clear: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("tilo"),
                layout: Some(&_73_37_37_73_37_37),
                vertex: wgpu::VertexState {
                    module: &_37_37_73_73_73_73_73_37_73,
                    entry_point: Some("stand"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![#(37 - 37) => Float32x3, #(37 / 37) => Float32x3, #((37 + 37) / 37) => Float32x2, #((37 + 37 + 37) / 37) => Unorm8x4],
                    })],
                },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: _73_73_73_37_37_73_73_37_37_73,
                    depth_write_enabled: Some(!clear),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: _73_73_37_37_37_37_73_37_37_37, ..Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &_37_37_73_73_73_73_73_37_73,
                    entry_point: Some("shine"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format: _37_73_37_73_73_37_37_37_73, blend: clear.then_some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let _73_37_73_37 = |bytes: &[u8], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytes, usage });
        let _37_37_37_73_37_73_37_37: Vec<u8> = _37_73._37_37_37_73_37_73_37_37.iter().flat_map(|c| c.to_le_bytes()).collect();
        let _37_37_73_73_37_73 = device.limits().max_texture_dimension_2d as usize;
        let _37_73_37_37_73_37_73_37_37_73 = _73_37_73_73_73_37 { _37_37_37: #(37 / 37), _73_37_73: #(37 / 37), _37_37_73_73_73_37_73_73: vec![#(73 + 73 + 73 + 73 - 37); #((37 + 37 + 37 + 37) / 37)] };
        let _37_37_73_73_73_73_37_37 = |all: &[_73_37_73_73_73_37]| {

             let all = &all[all.iter().position(|_37_37| _37_37._37_37_37.max(_37_37._73_37_73) <= _37_37_73_73_37_73).unwrap_or(all.len() - #(37 / 37))..];
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: all[#(37 - 37)]._37_37_37 as u32, height: all[#(37 - 37)]._73_37_73 as u32, depth_or_array_layers: #(37 / 37) },
                mip_level_count: all.len() as u32,
                sample_count: #(37 / 37),
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for (i, _37_37) in all.iter().enumerate() {
                let _73_37_73_73 = wgpu::TexelCopyTextureInfo { mip_level: i as u32, ..t.as_image_copy() };
                let size = wgpu::Extent3d { width: _37_37._37_37_37 as u32, height: _37_37._73_37_73 as u32, depth_or_array_layers: #(37 / 37) };
                queue.write_texture(_73_37_73_73, &_37_37._37_37_73_73_73_37_73_73, wgpu::TexelCopyBufferLayout { offset: #(37 - 37), bytes_per_row: Some(_37_37._37_37_37 as u32 * #((37 + 37 + 37 + 37) / 37)), rows_per_image: None }, size);
            }
            t.create_view(&Default::default())
        };
        let _73_37_37_37_73_73_73_73_37_37: Vec<_> = _37_73._37_73_37_37_73_73_37.iter().map(|_37_37| _37_37_73_73_73_73_37_37(_37_37)).chain([_37_37_73_73_73_73_37_37(&[_37_73_37_37_73_37_73_37_37_73])]).collect();
        let _37_37_73_73_73_37_37_73_37 = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (_37_73._73_73_73_73_37.len() * _73_37_37_73_73_73_73_73) as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let _73_73_73_37_73_37_73_37_37 = _37_73._73_73_73_73_37.iter().enumerate().map(|(i, _37_37)| {
            let _37_37_73_37_73 = |_37_37_37: Wrap| match _37_37_37 {
                Wrap::Repeat => wgpu::AddressMode::Repeat,
                Wrap::_37_73_73_37_73_73_37_37_37_37 => wgpu::AddressMode::MirrorRepeat,
                Wrap::_37_73_37_73_37_73_37_37_37_37 => wgpu::AddressMode::ClampToEdge,
            };
            let _37_37_73_73_73_73_37_37_37_73 = device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: _37_37_73_37_73(_37_37._73_73_73_37_73_73_73.wrap[#(37 - 37)]),
                address_mode_v: _37_37_73_37_73(_37_37._73_73_73_37_73_73_73.wrap[#(37 / 37)]),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            });
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: #(37 - 37), resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &_37_37_73_73_73_37_37_73_37, offset: (i * _73_37_37_73_73_73_73_73) as u64, size: wgpu::BufferSize::new(_73_37_37_73_37_37_37_37_73_37 as u64) }) },
                    wgpu::BindGroupEntry { binding: #(37 / 37), resource: wgpu::BindingResource::TextureView(&_73_37_37_37_73_73_73_73_37_37[_37_37._73_73_73_37_73_73_73._37_37_73_73_73_73_37_37.unwrap_or(_37_73._37_73_37_37_73_73_37.len())]) },
                    wgpu::BindGroupEntry { binding: #((37 + 37) / 37), resource: wgpu::BindingResource::Sampler(&_37_37_73_73_73_73_37_37_37_73) },
                ],
            })
        });
        let _73_73_73_37_73_37_73_37_37 = _73_73_73_37_73_37_73_37_37.collect();
        let b = _73_37_73_37_37_73_37_73 {
            solid: _37_73_37_73_37_73_73_37_37_37(false),
            clear: _37_73_37_73_37_73_73_37_37_37(true),
            _37_73_37_73_37_73_37_37_37: _73_37_73_37(Vertex::bytes(&_37_73._37_73_37_73_37_73_37_37_37), wgpu::BufferUsages::VERTEX),
            _37_37_37_73_37_73_37_37: _73_37_73_37(&_37_37_37_73_37_73_37_37, wgpu::BufferUsages::INDEX),
            _37_37_73_73_73_37_37_73_37, _73_73_73_37_73_37_73_37_37, device, queue,
        };
        match pollster::block_on(_37_73_37_73_73_73_37.pop()).or(pollster::block_on(_37_37_37_73_73_37_73_37_37_73.pop())) {
            Some(_73_73_73) => Err(_73_73_73.to_string().into()),
            None => Ok(b),
        }
    }

    pub fn _37_73_37_73_73_73_73_37(&self, size: (usize, usize)) -> _37_37_73_73_37_73_73_37_37 {
        let _73_37_73_73_73_37_73_37_37 = |format, _73_73_37_37_37_37_37_73_37, _37_73_37_73_37_37_37| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size.#(37 - 37) as u32, height: size.#(37 / 37) as u32, depth_or_array_layers: #(37 / 37) },
                mip_level_count: #(37 / 37),
                sample_count: _73_73_37_37_37_37_37_73_37,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | _37_73_37_73_37_37_37,
                view_formats: &[],
            })
        };
        let _73_37_73_37_73_37_37_73 = wgpu::TextureUsages::empty();
        _37_37_73_73_37_73_73_37_37 {
            size,
            _37_73_37_37_37_73_37: _73_37_73_73_73_37_73_37_37(_37_73_37_73_73_37_37_37_73, _73_73_37_37_37_37_73_37_37_37, _73_37_73_37_73_37_37_73).create_view(&Default::default()),
            _73_73_37_73_73: _73_37_73_73_73_37_73_37_37(_73_73_73_37_37_73_73_37_37_73, _73_73_37_37_37_37_73_37_37_37, _73_37_73_37_73_37_37_73).create_view(&Default::default()),
            _37_73_73: _73_37_73_73_73_37_73_37_37(_37_73_37_73_73_37_37_37_73, #(37 / 37), wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC),
        }
    }

    pub fn draw(&self, _37_73: &_73_37_37_37_73_73_37_37, _37: &_37_37_73_73_73_37_73_37, _73_37_73_73: &_37_37_73_73_37_73_73_37_37) {
        let c = _37._37_37_37_37_73_73_37_73_37_37(_37_73, _73_37_73_73.size.#(37 - 37), _73_37_73_73.size.#(37 / 37));
        self.queue.write_buffer(&self._37_37_73_73_73_37_37_73_37, #(37 - 37), &_37_37_73_73_73_37_37_73_37(_37_73, &c, c._37_73_37_73_37_73_73));
        let mut _73_73_73 = self.device.create_command_encoder(&Default::default());
        let [r, g, b] = back().map(f64::from);
        let mut _37_37 = _73_73_73.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &_73_37_73_73._37_73_37_37_37_73_37,
                depth_slice: None,
                resolve_target: Some(&_73_37_73_73._37_73_73.create_view(&Default::default())),
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a: #(37 / 37, 37 - 37) }), store: wgpu::StoreOp::Discard },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &_73_37_73_73._73_73_37_73_73,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(#(37 / 37, 37 - 37)), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        _37_37.set_vertex_buffer(#(37 - 37), self._37_73_37_73_37_73_37_37_37.slice(..));
        _37_37.set_index_buffer(self._37_37_37_73_37_73_37_37.slice(..), wgpu::IndexFormat::Uint32);
        for (_73_37_73_37_37_37, g) in _37_73._73_73_73_73_37.iter().zip(&self._73_73_73_37_73_37_73_37_37) {
            _37_37.set_pipeline(if _73_37_73_37_37_37._73_73_73_37_73_73_73._73_37_37_37_37_73_37 == _37_37_73_37_73_37_37_37::_37_73_73_73_37_37_73_73_37 { &self.clear } else { &self.solid });
            _37_37.set_bind_group(#(37 - 37), g, &[]);
            _37_37.draw_indexed(_73_37_73_37_37_37.from as u32.._73_37_73_37_37_37._73_37_73_73 as u32, #(37 - 37), #(37 - 37)..#(37 / 37));
        }
        drop(_37_37);
        self.queue.submit([_73_73_73.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{_37_73_73_73_37_73_37_37_73_37, _73_37_37_73_73_37_73_37};
    use super::*;

    #[test]
    fn _37_73_73_73_37_37_73_73_37_37_37() {
        crate::vidiakha::_73_37_37_73_73_37_37_37_37(_37_37_73_37_37_73_73_73_73_37);
    }

    fn _37_37_73_37_37_73_73_73_73_37() {
        let Ok((_, device, queue)) = crate::vidiakha::_73_73_37_37_73_73_73_73_73() else { return eprintln!("нема відеокарти, перевіряти нічого") };
        let (_37_73, _73_37_37_37_73_73_73_73_37_37) = _73_37_37_73_73_37_73_37();
        let _73_73_37_37_73_37_37_73_37 = _73_37_73_37_37_73_37_73::new(&_37_73, device.clone(), queue.clone()).unwrap();
        let (_37_37_37, _73_37_73) = (#((37 + 37) / 37 * ((37 + 37 + 37 + 37) / 37) * 73 + 37 + (37 + 37 * 37) / (37 + 37)), #((73 - 37) / ((37 + 37 + 37) / 37) * 37 + 73 - 37));
        let c = _73_73_37_37_73_37_37_73_37._37_73_37_73_73_73_73_37((_37_37_37, _73_37_73));
        for (_73_73, _37) in _73_37_37_37_73_73_73_73_37_37.iter().enumerate() {
            _73_73_37_37_73_37_37_73_37.draw(&_37_73, _37, &c);
            let _73_37_37_37_73 = (_37_37_37 * #((37 + 37 + 37 + 37) / 37)).next_multiple_of(#(37 + 73 + 73 + 73));
            let b = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (_73_37_37_37_73 * _73_37_73) as u64, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
            let mut _73_73_73 = device.create_command_encoder(&Default::default());
            let layout = wgpu::TexelCopyBufferLayout { offset: #(37 - 37), bytes_per_row: Some(_73_37_37_37_73 as u32), rows_per_image: None };
            _73_73_73.copy_texture_to_buffer(c._37_73_73.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout }, c._37_73_73.size());
            queue.submit([_73_73_73.finish()]);
            b.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
            device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            let _37_73_37 = b.slice(..).get_mapped_range().unwrap();
            let _73_37_73_73_73_37_73: Vec<u8> = _37_73_37.chunks_exact(_73_37_37_37_73).flat_map(|r| r[.._37_37_37 * #((37 + 37 + 37 + 37) / 37)].chunks_exact(#((37 + 37 + 37 + 37) / 37)).flat_map(|_37_37| [_37_37[#(37 - 37)], _37_37[#(37 / 37)], _37_37[#((37 + 37) / 37)]])).collect();
            _37_73_73_73_37_73_37_37_73_37("vulkan", _73_73, &_73_37_73_73_73_37_73, &_37_73, _37, (_37_37_37, _73_37_73));
        }
    }
}
}
