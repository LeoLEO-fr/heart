struct Frame {
    vp:mat4x4f,
    eye:vec4f, // camera xyz, aspect ratio
    beat:vec4f, // atrial & ventricular shortening, outlet and inlet opening
    view:vec4f, // mode, selected id, highlighted circuit, isolate
    flow:vec4f, // time, pulse, ejection, filling
    options:vec4f, // diameter, accumulated micro travel, local oxygen, exchange direction
}
@group(0) @binding(0) var<uniform> frame:Frame;
