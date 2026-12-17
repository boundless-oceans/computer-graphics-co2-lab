#version 330 core

in vec3 v_normal;
in vec3 v_world_position;

uniform vec4 u_color;
uniform vec4 u_light; // xyz points toward the key, w scales its intensity
uniform int u_bench; // 1 worktop, 2 enamel panels
uniform float u_selected;
uniform float u_unlit;
uniform vec2 u_shadow_center;
uniform float u_shadow_radius;
uniform float u_fresnel;
uniform float u_reflectivity;
uniform float u_specular;
uniform float u_alpha_edge;
uniform vec3 u_camera_position;
uniform bool u_beaker_glass;
uniform bool u_flask_glass;
uniform vec4 u_beaker_center; // base xyz and height
uniform vec3 u_camera_right;
uniform vec3 u_camera_up;
uniform sampler2D u_scene_color;

out vec4 frag_color;

float vertical_reflection(vec3 reflected, vec3 softbox) {
    float azimuth_match = dot(normalize(reflected.xz + vec2(0.0001)), normalize(softbox.xz));
    return pow(max(azimuth_match, 0.0), 32.0)
        * (1.0 - smoothstep(0.15, 0.9, abs(reflected.y - softbox.y)));
}

vec4 shade_beaker(vec3 normal, vec3 view_direction) {
    float incidence = dot(normal, view_direction);
    float grazing = pow(1.0 - abs(incidence), 3.0);
    vec3 reflected = reflect(-view_direction, normal);
    float strip = vertical_reflection(reflected, normalize(u_light.xyz)) * u_light.w;
    float lip = smoothstep(0.42, 0.95, abs(normal.y));
    vec3 reflection_color = mix(vec3(0.66, 0.74, 0.78), vec3(0.95, 0.97, 0.98), min(1.0, max(strip, lip)));
    reflection_color = mix(reflection_color, vec3(1.0, 0.82, 0.25), 0.45 * u_selected * grazing);

    vec2 radial = v_world_position.xz - u_beaker_center.xz;
    float outer_wall = smoothstep(0.35, 0.85, dot(normal.xz, normalize(radial + vec2(0.0001))));
    // Unnumbered reference ticks on the front outside surface only.
    float level = (v_world_position.y - u_beaker_center.y) / u_beaker_center.w * 14.0;
    float tick = floor(level + 0.5);
    float width = max(fwidth(level),0.005);
    float ink = 1.0 - smoothstep(0.04,0.04 + width,abs(level - tick));
    float along = dot(normalize(radial + vec2(0.0001)),vec2(0.866,0.5));
    float span = mod(tick,2.0) == 0.0 ? 0.32 : 0.17;
    if (outer_wall > 0.9 && incidence > 0.0 && radial.y > 0.0 && tick >= 2.0 && tick <= 11.0
        && along > 0.0 && along < span && ink > 0.0) {
        return vec4(vec3(0.96,0.99,1.0), 0.76 * ink);
    }
    float transmission = outer_wall * smoothstep(0.08, 0.42, incidence);
    if (transmission > 0.0) {
        vec2 size = vec2(textureSize(u_scene_color, 0));
        vec2 screen_normal = vec2(dot(normal, u_camera_right), dot(normal, u_camera_up));
        vec2 offset = screen_normal * (0.017 * size.y) * transmission;
        vec3 refracted = texture(u_scene_color, (gl_FragCoord.xy + offset) / size).rgb;
        float reflection = 0.02 + 0.26 * grazing + 0.22 * strip;
        return vec4(mix(refracted, reflection_color, reflection), 0.86 * transmission);
    }
    return vec4(reflection_color, 0.018 + 0.22 * grazing + 0.19 * lip + 0.10 * strip);
}

vec4 shade_flask(vec3 normal, vec3 view_direction) {
    float incidence = dot(normal, view_direction);
    float grazing = pow(1.0 - abs(incidence), 3.0);
    vec3 reflected = reflect(-view_direction, normal);
    float tilt = abs(normal.y);
    float shoulder = smoothstep(0.12, 0.48, tilt) * (1.0 - smoothstep(0.72, 0.90, tilt));
    float front_wall = smoothstep(0.0, 0.35, incidence);
    float strip = vertical_reflection(reflected, normalize(u_light.xyz)) * u_light.w
        * front_wall * mix(0.35, 1.0, shoulder);
    float foot_and_lip = smoothstep(0.72, 0.96, tilt);

    vec3 color = mix(u_color.rgb, vec3(0.96, 0.98, 1.0), min(1.0, max(strip, foot_and_lip)));
    color = mix(color, vec3(1.0, 0.82, 0.25), u_selected * 0.55 * grazing);
    float alpha = u_color.a + 0.26 * grazing + 0.34 * strip + 0.08 * foot_and_lip;
    return vec4(color, alpha);
}

void main() {
    vec3 normal = normalize(v_normal);
    vec3 view_direction = normalize(u_camera_position - v_world_position);
    if (u_beaker_glass) {
        frag_color = shade_beaker(normal, view_direction);
        return;
    }
    if (u_flask_glass) {
        frag_color = shade_flask(normal, view_direction);
        return;
    }
    float facing = abs(dot(normal, view_direction));
    float fresnel = pow(1.0 - facing, 3.0) * u_fresnel;
    float rim = pow(1.0 - facing, 2.0);

    vec3 color;
    float alpha = u_color.a;

    if (u_bench == 1 && normal.y < 0.5) {
        float bevel = smoothstep(-4.0,-1.0,v_world_position.y);
        color = u_color.rgb * (0.49 + 0.24 * max(dot(normal,u_light.xyz),0.0) * u_light.w) + 0.14 * bevel;
    } else if (u_bench == 1) {
        vec2 p = v_world_position.xz;
        vec2 to_key = p - 215.0 * u_light.xz;
        float pool = exp(-dot(to_key, to_key) / 92000.0);
        color = u_color.rgb * (0.74 + 0.32 * pool * u_light.w);
        color += vec3(0.13, 0.12, 0.10) * pool * u_light.w;
        color += vec3(0.075, 0.095, 0.11) * rim;
    } else if (u_unlit > 0.5) {
        color = u_color.rgb;
        if (u_shadow_radius > 0.0) {
            vec2 p = (v_world_position.xz - u_shadow_center) / u_shadow_radius;
            float contact = 1.0 - smoothstep(0.58, 1.28, length(p));
            float cast = 1.0 - smoothstep(0.32, 1.48, length(p + 0.89 * u_light.xz));
            alpha *= 1.65 * contact + 0.78 * cast * u_light.w;
        }
    } else {
        vec3 light_direction = normalize(u_light.xyz);
        vec3 fill_direction = normalize(vec3(-0.55, 0.35, 0.55));
        vec3 rim_direction = normalize(vec3(-0.45, 0.55, -0.75));
        vec3 rim_right_direction = normalize(vec3(0.55, 0.45, -0.70));
        vec3 top_direction = normalize(vec3(-0.10, 0.95, 0.25));
        vec3 front_direction = normalize(vec3(0.15, 0.25, 0.95));
        vec3 bottom_direction = normalize(vec3(0.0, -0.55, 0.85));

        float diffuse = max(dot(normal, light_direction), 0.0) * u_light.w;
        float fill_diffuse = abs(dot(normal, fill_direction));
        float rim_diffuse = abs(dot(normal, rim_direction));
        float rim_right_diffuse = abs(dot(normal, rim_right_direction));
        float top_diffuse = abs(dot(normal, top_direction));
        float front_diffuse = abs(dot(normal, front_direction));
        float bottom_diffuse = abs(dot(normal, bottom_direction));

        vec3 key_half = normalize(light_direction + view_direction);
        vec3 fill_half = normalize(fill_direction + view_direction);
        vec3 rim_half = normalize(rim_direction + view_direction);
        vec3 rim_right_half = normalize(rim_right_direction + view_direction);
        vec3 top_half = normalize(top_direction + view_direction);
        vec3 front_half = normalize(front_direction + view_direction);
        vec3 bottom_half = normalize(bottom_direction + view_direction);
        float key_specular = pow(max(dot(normal, key_half), 0.0), 64.0) * u_specular * u_light.w;
        float fill_specular = pow(max(dot(normal, fill_half), 0.0), 48.0) * u_specular * 0.70;
        float rim_specular = pow(max(dot(normal, rim_half), 0.0), 64.0) * u_specular * 0.95;
        float rim_right_specular = pow(max(dot(normal, rim_right_half), 0.0), 64.0) * u_specular * 0.60;
        float top_specular = pow(max(dot(normal, top_half), 0.0), 48.0) * u_specular * 0.45;
        float front_specular = pow(max(dot(normal, front_half), 0.0), 32.0) * u_specular * 0.30;
        float bottom_specular = pow(max(dot(normal, bottom_half), 0.0), 24.0) * u_specular * 0.15;

        float medium_key = pow(max(dot(normal, key_half), 0.0), 24.0) * 0.15 * u_light.w;
        float medium_fill = pow(max(dot(normal, fill_half), 0.0), 20.0) * 0.08;
        float medium_rim = pow(max(dot(normal, rim_half), 0.0), 28.0) * 0.12;
        float band_reflection = (medium_key + medium_fill + medium_rim) * u_specular;

        vec3 reflected = reflect(-view_direction, normal);
        vec3 environment = mix(
            vec3(0.24, 0.29, 0.35),
            vec3(0.82, 0.90, 0.98),
            clamp(reflected.y * 0.5 + 0.5, 0.0, 1.0)
        );
        vec3 softbox_left = light_direction;
        vec3 softbox_right = normalize(vec3(0.55, 0.35, 0.75));
        vec3 softbox_top = normalize(vec3(-0.05, 1.0, 0.25));
        float softbox_1 = pow(max(dot(reflected, softbox_left), 0.0), 18.0) * 0.85 * u_light.w;
        float softbox_2 = pow(max(dot(reflected, softbox_right), 0.0), 28.0) * 0.45;
        float softbox_3 = pow(max(dot(reflected, softbox_top), 0.0), 24.0) * 0.40;
        environment += vec3(0.95, 0.97, 1.0) * (softbox_1 + softbox_2 + softbox_3);
        float edge_reflection = pow(1.0 - facing, 4.0) * u_reflectivity;

        color = u_color.rgb * (0.28 + 0.50 * diffuse + 0.14 * fill_diffuse
            + 0.22 * rim_diffuse + 0.10 * rim_right_diffuse
            + 0.15 * top_diffuse + 0.10 * front_diffuse + 0.05 * bottom_diffuse);
        color += vec3(key_specular + fill_specular + rim_specular + rim_right_specular
            + top_specular + front_specular + bottom_specular);
        color += vec3(band_reflection);
        color += environment * u_reflectivity * (0.18 + 0.82 * fresnel);
        color += vec3(0.62, 0.72, 0.80) * edge_reflection * 0.30;
        color += rim * vec3(0.10, 0.12, 0.14);
        alpha = clamp(alpha + u_alpha_edge * fresnel, 0.0, 1.0);
    }

    if (u_bench == 2) {
        // Soft occlusion under the worktop and the two rows of handles.
        vec3 p = v_world_position;
        float shade = 0.70 + 0.26 * smoothstep(-810.0,-190.0,p.y);
        shade *= 1.0 - 0.36 * smoothstep(-108.0,-31.0,p.y);
        if (abs(normal.z) > 0.99 && abs(p.z) > 324.0) {
            float x = mod(p.x + 190.0,380.0) - 190.0;
            float y = p.y + (p.y > -196.0 ? 117.0 : 253.0);
            vec2 d = vec2(max(abs(x + 10.0*u_light.x)-72.0,0.0),y+14.0);
            shade *= 1.0 - 0.27 * exp(-dot(d,d)/220.0);
            shade *= 1.0 - 0.22 * smoothstep(182.0,187.0,abs(x));
        }
        color *= shade;
    }

    if (u_selected > 0.0) {
        vec3 highlight = vec3(1.0, 0.82, 0.25);
        float highlight_strength = mix(0.45 * rim, 0.28, u_color.a);
        color = mix(color, highlight, highlight_strength * u_selected);
    }

    frag_color = vec4(color, alpha);
}
