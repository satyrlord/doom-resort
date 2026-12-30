//! Darken nearby creases using the depth already written by the forward pass.
use crate::display::VideoSettings;
use bevy::{
    core_pipeline::{
        core_3d::graph::{Core3d, Node3d},
        fullscreen_vertex_shader::fullscreen_shader_vertex_state,
    },
    ecs::query::QueryItem,
    prelude::*,
    render::{
        RenderApp,
        render_graph::{
            NodeRunError, RenderGraphApp, RenderGraphContext, RenderLabel, ViewNode, ViewNodeRunner,
        },
        render_resource::{
            binding_types::{texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer},
            *,
        },
        renderer::{RenderContext, RenderDevice},
        view::{ViewDepthTexture, ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
};

const SHADER: Handle<Shader> = Handle::weak_from_u128(0x9370_8490_10bb_4bf3_b0eb_9c83_a5ce_8d16);

pub(super) struct OcclusionPlugin;

impl Plugin for OcclusionPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SHADER.id(),
            Shader::from_wgsl(include_str!("occlusion.wgsl"), "doom_resort/occlusion.wgsl"),
        );
    }

    fn finish(&self, app: &mut App) {
        let render = app.sub_app_mut(RenderApp);
        render
            .init_resource::<Pipelines>()
            .add_render_graph_node::<ViewNodeRunner<OcclusionNode>>(Core3d, Occlusion)
            .add_render_graph_edges(Core3d, (Node3d::EndMainPass, Occlusion, Node3d::Bloom));
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, RenderLabel)]
struct Occlusion;

struct Pipeline {
    layout: BindGroupLayout,
    id: CachedRenderPipelineId,
}

#[derive(Resource)]
struct Pipelines {
    single: Pipeline,
    multisampled: Pipeline,
}

impl FromWorld for Pipelines {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let cache = world.resource::<PipelineCache>();
        let prepare = |multisampled| {
            let depth = if multisampled {
                texture_depth_2d_multisampled()
            } else {
                texture_depth_2d()
            };
            let layout = device.create_bind_group_layout(
                "resort_occlusion",
                &BindGroupLayoutEntries::sequential(
                    ShaderStages::FRAGMENT,
                    (depth, uniform_buffer::<ViewUniform>(true)),
                ),
            );
            // Multiply the resolved HDR image in place. No colour copy or
            // normal prepass is necessary, including at 2x and 4x MSAA.
            let blend = BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::Zero,
                    dst_factor: BlendFactor::Src,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent::REPLACE,
            };
            let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some("resort_occlusion".into()),
                layout: vec![layout.clone()],
                vertex: fullscreen_shader_vertex_state(),
                fragment: Some(FragmentState {
                    shader: SHADER,
                    shader_defs: if multisampled {
                        vec!["MULTISAMPLED".into()]
                    } else {
                        vec![]
                    },
                    entry_point: "fragment".into(),
                    targets: vec![Some(ColorTargetState {
                        format: ViewTarget::TEXTURE_FORMAT_HDR,
                        blend: Some(blend),
                        write_mask: ColorWrites::COLOR,
                    })],
                }),
                primitive: default(),
                depth_stencil: None,
                multisample: default(),
                push_constant_ranges: Vec::new(),
                zero_initialize_workgroup_memory: false,
            });
            Pipeline { layout, id }
        };
        Self {
            single: prepare(false),
            multisampled: prepare(true),
        }
    }
}

#[derive(Default)]
struct OcclusionNode;

impl ViewNode for OcclusionNode {
    type ViewQuery = (
        &'static ViewTarget,
        &'static ViewDepthTexture,
        &'static ViewUniformOffset,
        &'static Msaa,
    );

    fn run(
        &self,
        _: &mut RenderGraphContext,
        context: &mut RenderContext,
        (target, depth, offset, msaa): QueryItem<Self::ViewQuery>,
        world: &World,
    ) -> Result<(), NodeRunError> {
        if !target.is_hdr() || !world.resource::<VideoSettings>().ambient_occlusion {
            return Ok(());
        }
        let pipelines = world.resource::<Pipelines>();
        let pass = if *msaa == Msaa::Off {
            &pipelines.single
        } else {
            &pipelines.multisampled
        };
        let Some(pipeline) = world
            .resource::<PipelineCache>()
            .get_render_pipeline(pass.id)
        else {
            return Ok(());
        };
        let Some(view) = world.resource::<ViewUniforms>().uniforms.binding() else {
            return Ok(());
        };
        let group = context.render_device().create_bind_group(
            "resort_occlusion",
            &pass.layout,
            &BindGroupEntries::sequential((depth.view(), view)),
        );
        let mut encoder = context.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("resort_occlusion"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: target.main_texture_view(),
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                },
            })],
            ..default()
        });
        encoder.set_render_pipeline(pipeline);
        encoder.set_bind_group(0, &group, &[offset.offset]);
        encoder.draw(0..3, 0..1);
        Ok(())
    }
}
