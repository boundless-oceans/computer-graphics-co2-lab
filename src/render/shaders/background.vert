#version 330 core

uniform mat4 u_view_proj;
out vec3 v_origin;
out vec3 v_ray;

void main() {
    vec2 positions[3] = vec2[](
        vec2(-1.0, -1.0),
        vec2(3.0, -1.0),
        vec2(-1.0, 3.0)
    );
    gl_Position = vec4(positions[gl_VertexID], 0.0, 1.0);
    mat4 inv = inverse(u_view_proj);
    vec4 near_point = inv * vec4(gl_Position.xy, -1.0, 1.0);
    vec4 far_point = inv * vec4(gl_Position.xy, 1.0, 1.0);
    v_origin = near_point.xyz / near_point.w;
    v_ray = far_point.xyz / far_point.w - v_origin;
}
