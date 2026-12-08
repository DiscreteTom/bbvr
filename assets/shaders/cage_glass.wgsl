fn surface(input: SurfaceInput) -> vec4<f32> {
    let tint = shader_base_color() * input.vertex_color;
    let scan = 0.88 + 0.12 * sin(input.world_position.y * 18.0 + input.uv.x * 6.0);
    return vec4<f32>(tint.rgb * scan, tint.a);
}
