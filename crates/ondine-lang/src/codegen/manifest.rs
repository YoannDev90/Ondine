use crate::ast::Rgba;
use crate::ir::{Channel, CheckedScene};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ManifestLayer {
    pub qml: String,
    pub shader: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Manifest {
    pub schema: u32,
    pub generation: u32,
    pub hash: String,
    pub background: String,
    pub palette: Vec<String>,
    pub channel_order: Vec<String>,
    pub layers: Vec<ManifestLayer>,
}

impl Manifest {
    pub fn generation(mut self, generation: u32) -> Self {
        self.generation = generation;
        self
    }

    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("manifest serialises");
        json.push('\n');
        json
    }
}

pub fn hex(color: Rgba) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(color.r),
        byte(color.g),
        byte(color.b)
    )
}

pub fn build(scene: &CheckedScene, hash: &str) -> Manifest {
    Manifest {
        schema: 1,
        generation: 0,
        hash: hash.to_string(),
        background: hex(scene.background),
        palette: scene.palette.iter().copied().map(hex).collect(),
        channel_order: Channel::ORDER
            .iter()
            .map(|channel| channel.name().to_string())
            .collect(),
        layers: vec![ManifestLayer {
            qml: format!("layer.{hash}.qml"),
            shader: format!("field.{hash}.frag.qsb"),
        }],
    }
}
