#version 330 core

in vec3 v_origin;
in vec3 v_ray;
out vec4 frag_color;

uniform sampler2D u_room;
uniform float u_blur;

void main() {
    // Filter only the distant fittings. The experiment stays in focus.
    if (u_blur > 0.0) {
        vec2 size = vec2(textureSize(u_room,0));
        vec2 uv = gl_FragCoord.xy / size;
        vec3 sum = vec3(0);
        for (int i=-1; i<=1; ++i) {
            for (int j=-1; j<=1; ++j) {
                float weight = float((2-abs(i)) * (2-abs(j)));
                sum += texture(u_room, uv + vec2(i,j)*u_blur/size).rgb * weight;
            }
        }
        frag_color = vec4(sum / 16.0, 1.0);
        return;
    }
    vec3 ray = normalize(v_ray);
    vec2 origin = clamp(v_origin.xz, vec2(-3390.0), vec2(3390.0));
    vec2 side = mix(vec2(-1), vec2(1), greaterThanEqual(ray.xz, vec2(0)));
    vec2 t = (3400.0 - side * origin) / max(abs(ray.xz), vec2(0.0001));
    vec2 hit = origin + ray.xz * min(t.x, t.y);
    float x = t.x < t.y ? hit.y * side.x : -hit.x * side.y;
    float y = v_origin.y + min(t.x, t.y) * ray.y;
    if (y < -851.0) {
        vec2 p = origin + ray.xz * ((-851.0 - v_origin.y) / ray.y);
        vec2 edge = abs(mod(p + 300.0,600.0) - 300.0);
        float grout = 1.0 - smoothstep(1.0,4.0,min(edge.x,edge.y));
        float shadow = 1.0 - smoothstep(0.0,320.0,length(max(abs(p)-vec2(535,275),0.0)));
        frag_color = vec4(vec3(0.38,0.44,0.46) * (1.0-0.55*shadow-0.10*grout),1.0);
        return;
    }
    float daylight = exp(-abs(x+1755.0)/1420.0);
    vec3 paint = mix(vec3(0.24,0.33,0.37),vec3(0.52,0.64,0.68),smoothstep(-540.0,1450.0,y));
    paint += vec3(0.13,0.15,0.15)*daylight*(1.0-smoothstep(2600.0,3400.0,abs(x)));
    paint *= 1.0 - 0.20*smoothstep(2900.0,3400.0,abs(x));
    paint *= 0.62 + 0.38*smoothstep(-788.0,-778.0,y);
    frag_color = vec4(paint,1.0);
}
