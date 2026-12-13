#if __VERSION__ == 100
#define in varying
#define texture texture2D
#define outputColor gl_FragColor
#else
out vec4 outputColor;
#endif

in mediump vec3 pigment;
#if __VERSION__ == 100 && !defined(GL_FRAGMENT_PRECISION_HIGH)
in mediump vec4 coordinates;
#else
in highp vec4 coordinates;
#endif
in mediump vec3 atmosphere;

uniform sampler2D paint;
uniform int mode;
uniform mediump float evening;

vec3 sky() {
    vec4 weather = texture(paint, coordinates.xy);
    vec3 skyColor = mix(pigment, atmosphere, weather.r);
    skyColor += vec3(0.61, 0.096, 0.172) * (weather.a * evening);
    vec3 shade = mix(vec3(0.60, 0.78, 0.98), vec3(0.46, 0.345, 0.688), evening);
    vec3 sunlight = mix(vec3(1.0, 0.998, 0.97), vec3(1.0, 0.837, 0.54), evening);
    vec3 cloud = mix(shade, sunlight, weather.b);
    cloud.r += evening * weather.b * (1.0 - weather.b);
    float above = clamp(coordinates.z * 42.0, 0.0, 1.0);
    vec3 skyLight = mix(skyColor, cloud, weather.g);
    float glow = max(weather.a * 2.0 - 0.96, 0.0) * evening;
    return mix(atmosphere, skyLight + glow * vec3(0.85, 0.51, 0.24), above);
}

vec3 sea() {
    vec2 swell = texture(paint, coordinates.xy).rg;
    vec2 chop = texture(paint, coordinates.zw + 0.013 * swell.r).rg;
    vec2 range = pigment.xy;
    float depth = min(dot(range, range), 1.0);
    float ripple = swell.r + 0.62 * chop.r - 0.79;
    vec3 shallows = mix(vec3(0.035, 0.775, 0.775), vec3(0.332, 0.435, 0.686), evening);
    vec3 color = mix(shallows, atmosphere, depth);
    color += vec3(0.18, 0.28, 0.165) * ripple;
    float path = range.x - 0.25 * range.y;
    float reflection = max(0.0, 1.0 - 18.0 * path * path) * evening;
    color += vec3(0.72, 0.29, 0.034) * reflection * (0.38 + ripple);
    float crest = clamp(swell.g * (0.65 + chop.r) + chop.g * (0.25 + swell.r), 0.0, 1.0);
    return mix(color, vec3(0.964, 1.0, 1.0) - vec3(0.0, 0.09, 0.33) * evening, crest);
}

vec3 falls() {
    vec2 plume = texture(paint, coordinates.xy).ba;
    vec2 spray = texture(paint, coordinates.zw).ba;
    float white = clamp(0.98 * plume.x + 0.37 * spray.x + plume.y + 0.52 * spray.y - 0.14, 0.0, 1.0);
    return mix(pigment, atmosphere, white);
}

void main() {
    vec3 color = pigment;
    if (mode == 4) color = sky();
    else if (mode == 2) color = sea();
    else if (mode == 3) color = falls();
    else if (mode == 7) color *= mix(vec3(1.0), texture(paint, coordinates.xy).rgb * 1.25, coordinates.z);
    outputColor = vec4(color, 1.0);
}
