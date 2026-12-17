#version 330 core

in vec3 v_origin;
in vec3 v_ray;
out vec4 frag_color;

// Smooth silhouettes suggest distant objects without blurring the instruments.
float box(vec2 p, vec2 half_size, float blur) {
    vec2 d = abs(p) - half_size;
    return 1.0 - smoothstep(-blur, blur, max(d.x, d.y));
}

vec3 wall(vec2 p) {
    vec3 paint = mix(vec3(0.19, 0.28, 0.33), vec3(0.41, 0.54, 0.59),
                     smoothstep(-140.0, 460.0, p.y));
    float daylight = exp(-abs(p.x + 850.0) * 0.0017);
    paint += vec3(0.21, 0.23, 0.21) * daylight;

    // Frosted window with broad mullions and a diffuse sill.
    vec2 w = p - vec2(-850.0, 390.0);
    float pane = box(w, vec2(366.0, 410.0), 46.0);
    float frame = smoothstep(0.0, 54.0, abs(mod(w.x + 122.0, 244.0) - 122.0));
    vec3 sky = mix(vec3(0.53, 0.73, 0.76), vec3(1.0, 0.99, 0.90),
                   smoothstep(-400.0, 50.0, w.y));
    paint = mix(paint, sky, pane * (0.48 + 0.44 * frame));
    paint += vec3(0.13) * box(w + vec2(0, 420), vec2(400, 12), 24.0);

    // Two shelves of amber and blue reagent bottles.
    vec2 rack = p - vec2(690.0, -120.0);
    float row = floor(rack.y / 300.0);
    float col = floor(rack.x / 120.0);
    vec2 cell = mod(rack, vec2(120, 300));
    float seed = fract(sin(col * 72.1 + row * 19.4) * 453.7);
    float h = 56.0 + seed * 42.0;
    float body = box(cell - vec2(60, h), vec2(35, h), 26.0);
    float cap = box(cell - vec2(60, 2.0*h + 10.0), vec2(21, 18), 20.0);
    vec3 tint = seed > 0.54 ? vec3(0.44, 0.28, 0.15) : vec3(0.10, 0.23, 0.28);
    float rack_mask = box(rack, vec2(490, 310), 35.0);
    float bottles = rack_mask * (1.0 - smoothstep(265.0, 300.0, rack.y));
    paint = mix(paint, tint, bottles * max(body, cap) * 0.48);
    paint += vec3(0.11) * body * bottles * box(cell - vec2(60, h), vec2(38, 20), 19.0);
    paint *= 1.0 - 0.36 * rack_mask * (1.0 - smoothstep(0.0, 42.0, min(cell.y, 300.0-cell.y)));
    return paint;
}

void main() {
    // A distant square room. Fade to the floor before grazing rays diverge.
    vec3 ray = normalize(v_ray);
    vec2 origin = clamp(v_origin.xz, vec2(-2790.0), vec2(2790.0));
    vec2 side = mix(vec2(-1), vec2(1), greaterThanEqual(ray.xz, vec2(0)));
    vec2 t = (2800.0 - side * origin) / max(abs(ray.xz), vec2(0.0001));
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
    x *= 1250.0/2800.0;
    vec3 color = mix(wall(vec2(x,y*0.56)), vec3(0.24,0.33,0.38), smoothstep(1140.0,1250.0,abs(x)));
    color = mix(vec3(0.15,0.22,0.26), color, smoothstep(-610.0,-90.0,y));
    color = mix(color, vec3(0.55,0.64,0.68), smoothstep(650.0,970.0,y));
    frag_color = vec4(color, 1.0);
}
