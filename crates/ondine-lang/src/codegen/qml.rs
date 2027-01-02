pub fn emit(hash: &str, samplers: bool, follows: bool) -> String {
    // A ShaderEffect only samples a texture through a property it declares, so
    // a scene that reads a field has to name the two the host hands in.
    // A member with no property keeps the buffer's zero, and for the palette a
    // zero is a full slide, not "as written": the default has to be 0.5 or a
    // thumbnail and the first frame would show the ramp at its far end.
    let palette = if follows {
        "\x20   property real u_palette: 0.5\n"
    } else {
        ""
    };
    let fields = if samplers {
        "\x20   property var u_fronds: null\n\
         \x20   property var u_water: null\n"
    } else {
        ""
    };
    format!(
        "import QtQuick\n\n\
         ShaderEffect {{\n\
         \x20   property vector2d u_res: Qt.vector2d(width, height)\n\
         \x20   property real u_time: 0\n\
         \x20   property real u_chan0: 0\n\
         \x20   property real u_chan1: 0\n\
         \x20   property real u_chan2: 0\n\
         \x20   property real u_chan3: 0\n\
         \x20   property real u_chan4: 0\n\
         \x20   property real u_chan5: 0\n\
         \x20   property real u_moon_phase: 0\n\
         \x20   property real u_moon_height: 0\n\
         {palette}\n\
         {fields}\
         \x20   fragmentShader: \"field.{hash}.frag.qsb\"\n\
         }}\n"
    )
}
