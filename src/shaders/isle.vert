#if __VERSION__ == 100
#define in attribute
#define out varying
#define INSTANCE 0
uniform mat4 poses[1];
#else
#define INSTANCE gl_InstanceID
uniform mat4 poses[32];
#endif

in vec3 vertexPosition;
in vec4 vertexColor;
in vec3 vertexNormal;

uniform mat4 viewProjection;
uniform mat4 joints[15];
uniform bool rigged;
uniform int mode;
uniform vec4 cameraTime;
uniform mediump float evening;

out mediump vec3 pigment;
#if __VERSION__ == 100 && !defined(GL_FRAGMENT_PRECISION_HIGH)
out mediump vec4 coordinates;
#else
out highp vec4 coordinates;
#endif
out mediump vec3 atmosphere;

vec3 illuminate(vec3 normal, vec3 toEye) {
    float slope = abs(normal.y);
    float sun = abs(dot(normal, vec3(-0.49, 0.82, 0.30)));
    float light = 0.16 * slope + 0.18 * sun + 0.66 * smoothstep(0.38, 0.55, sun);
    if (mode == 1) light = max(light, 0.38 + 0.37 * slope);
    if (mode == 6) light = 0.40 + 0.60 * light;

    vec3 shade = mix(vec3(0.64, 0.78, 0.94), vec3(0.63, 0.54, 0.78), evening);
    vec3 warm = mix(vec3(1.075, 1.03, 0.945), vec3(1.19, 0.88, 0.63), evening);
    vec3 color = vertexColor.rgb * mix(shade, warm, light);
    color += (1.0 - light) * vec3(0.012, 0.045, 0.068);
    if (mode == 6) {
        float edge = 1.0 - abs(dot(normal, toEye));
        color += edge * edge * vec3(0.18, 0.16, 0.11) + vec3(0.026, 0.021, 0.012);
    }
    return color;
}

void main() {
    mat4 pose = poses[INSTANCE];
    vec3 position = vertexPosition;
    vec3 normal = vertexNormal;
    if (rigged) {
        mat4 joint = joints[int(min(vertexColor.a * 255.0 + 0.5, 14.0))];
        position = (joint * vec4(position, 1.0)).xyz;
        normal = mat3(joint) * normal;
    }
    vec3 world = (pose * vec4(position, 1.0)).xyz;
    float time = cameraTime.w;
    if (mode == 1) {
        float gust = sin(dot(world.xz, vec2(0.72, 0.49)) - time * 1.87);
        float flutter = sin(dot(world, vec3(1.4, 3.7, 1.2)) - time * 3.4);
        world.xz += vec2(0.048, 0.021) * (gust + 0.55 * flutter);
    }
    gl_Position = viewProjection * vec4(world, 1.0);
    vec3 offset = world - cameraTime.xyz;
    coordinates = vec4(0.0);
    pigment = vertexColor.rgb;
    atmosphere = mix(vec3(0.52, 0.848, 0.964), vec3(1.0, 0.654, 0.528), evening);

    if (mode == 4) {
        gl_Position.z = gl_Position.w;
        vec3 ray = normalize(offset);
        coordinates.xy = 0.5 + ray.xz * (0.47 / (1.0 + max(ray.y, -0.34)));
        coordinates.z = ray.y;
        pigment = mix(vec3(0.045, 0.395, 0.885), vec3(0.20, 0.248, 0.634), evening);
        atmosphere = mix(vec3(0.69, 0.913, 1.0), vec3(1.0, 0.728, 0.431), evening);
    } else if (mode == 2) {
        coordinates.xy = world.xz * vec2(0.045, 0.059) + vec2(0.011, 0.031) * time;
        coordinates.zw = mat2(1.1, 1.36, -1.36, 1.1) * coordinates.xy - vec2(0.012, 0.084) * time;
        pigment.xy = offset.xz * 0.018;
        atmosphere = mix(vec3(0.026, 0.436, 0.811), vec3(0.612, 0.425, 0.65), evening);
    } else if (mode == 3) {
        float across = world.x + world.z * 0.73;
        coordinates.xy = vec2(across * 0.136, world.y * 0.053 + time * 0.37);
        coordinates.zw = vec2(across * 0.215 + 0.35, world.y * 0.106 + time * 0.61);
        pigment = mix(vec3(0.064, 0.597, 0.803), vec3(0.38, 0.40, 0.68), evening);
        atmosphere = mix(vec3(0.974, 1.0, 1.0), vec3(1.0, 0.844, 0.72), evening);
    } else if (mode != 5) {
        mat3 basis = mat3(pose);
        vec3 scaleSquared = vec3(dot(basis[0], basis[0]), dot(basis[1], basis[1]), dot(basis[2], basis[2]));
        normal = basis * (normal / max(scaleSquared, vec3(0.000001)));
        normal *= inversesqrt(max(dot(normal, normal), 0.000001));
        float distanceToEye = length(offset);
        pigment = illuminate(normal, -offset / max(distanceToEye, 0.001));
        float haze = clamp((distanceToEye - 9.0) * 0.00545, 0.0, 0.88);
        pigment = mix(pigment, atmosphere, haze);
        if (mode == 7) {
            coordinates.xy = (world.xz + world.y * vec2(-0.56, 0.39)) * 0.14;
            coordinates.z = abs(normal.y);
        }
    }
}
