pub mod glsl;
pub mod manifest;
pub mod qml;

use crate::ir::CheckedScene;

pub use manifest::{Manifest, ManifestLayer};

#[derive(Debug, Clone)]
pub struct Generated {
    pub glsl: String,
    pub layer_qml: String,
    pub manifest: Manifest,
}

pub fn codegen(scene: &CheckedScene, hash: &str) -> Generated {
    let glsl = glsl::emit(scene);
    Generated {
        layer_qml: qml::emit(
            hash,
            glsl.contains("u_fronds") || glsl.contains("u_water"),
            scene.program.palette_follow.is_some(),
        ),
        glsl,
        manifest: manifest::build(scene, hash),
    }
}
