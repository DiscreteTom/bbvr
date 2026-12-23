fn surface(input: SurfaceInput) -> vec4<f32> {
    var tint = shader_base_color() * input.vertex_color;
    let scan = 0.88 + 0.12 * sin(input.world_position.y * 18.0 + input.uv.x * 6.0);
    // During travel the mesh is white, so its alpha still carries the run fade.
    let radius = shader_param(0).x;
    if radius > 0.0 {
        let distance_to_edge = length(input.uv - vec2<f32>(0.5)) - radius;
        let pane = smoothstep(-0.012, 0.012, distance_to_edge);
        let glass = mix(shader_param(2), shader_param(1), pane);
        // A narrow cyan edge trails off into a softer halo on both sides.
        let d = abs(distance_to_edge);
        let rim = 1.0 - smoothstep(0.002, 0.009, d);
        let halo = 1.0 - smoothstep(0.0, 0.035, d);
        let light = (0.70 * rim + 0.23 * halo) * smoothstep(0.0, 0.035, radius);
        tint *= mix(glass, vec4<f32>(shader_param(3).rgb, 1.0), light);
    }
    return vec4<f32>(tint.rgb * scan, tint.a);
}
