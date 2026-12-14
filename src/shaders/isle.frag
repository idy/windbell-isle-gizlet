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
in highp vec3 sunSpace;
uniform sampler2D sunlight;
uniform highp vec4 cameraTime;

uniform sampler2D paint;
uniform int mode;
uniform mediump float evening;

vec3 sky() {
    vec3 painted = texture(paint, coordinates.xy).rgb;
    float glow = max(0.0, 1.0 - 1.25 * abs(coordinates.z - 0.11));
    vec3 dusk = vec3(0.20, 0.14, 0.38) + painted * vec3(0.87, 0.42, 0.51);
    dusk += glow * vec3(0.47, 0.24, -0.10);
    return mix(painted, dusk, evening);
}

vec3 surface() {
    if (coordinates.w < 0.5) return pigment;
    float material = floor(coordinates.w + 0.5);
    vec2 tile = vec2(mod(material - 1.0,2.0),floor((material - 1.0)*0.5));
    highp vec2 local = 1.0 - abs(mod(coordinates.xy, 2.0) - 1.0);
    highp vec2 uv = tile * 0.5 + vec2(0.016) + 0.468 * local;
    vec3 detail = texture(paint, uv).rgb;
    vec3 gain;
    if (material < 1.5) gain = vec3(0.51,0.61,0.58) + detail*vec3(0.78,0.52,1.27);
    else if (material < 2.5) gain = vec3(0.24,0.33,0.49) + detail*vec3(0.95,1.12,1.62);
    else if (material < 3.5) gain = vec3(0.23,0.32,0.39) + detail*vec3(1.25,1.08,1.03);
    else gain = vec3(0.15,0.21,0.33)+detail*vec3(0.88,0.91,0.99);
    return pigment * mix(gain,vec3(1.0),coordinates.z);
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
    if (mode == 9) {
        vec2 point=coordinates.xy;
        float contact = max(0.0,1.0-dot(point,point)*4.0);
        point-=vec2(-0.39,0.19);
        point.y+=point.x*0.56;
        point*=vec2(1.9,3.8);
        float silhouette=clamp(4.0 - dot(point,point)*3.7,0.0,1.0);
        outputColor=vec4(0.04,0.085,0.21,0.36*contact+0.43*silhouette);
        return;
    }
    vec3 color = pigment;
    if (mode == 12 || mode == 13) {
        color=texture(paint,coordinates.xy).rgb;
        bool kid=mode==12;
        vec2 pixel=kid ? coordinates.xy*vec2(1312.0,1199.0)-vec2(339.,360.) :
                         coordinates.xy*vec2(1122.,1402.)-vec2(269.,211.);
        if(coordinates.w>0.5){
            vec2 eyelid=vec2(abs(pixel.x)-(kid?76.:36.),pixel.y);
            vec2 eye=eyelid/(kid?vec2(72.,50.):vec2(30.,22.));
            float zone=1.-smoothstep(0.81,1.04,length(eye));
            float lash=1.-smoothstep(0.04,0.12,max(abs(eye.y-(0.42*eye.x*eye.x-0.09)),abs(eye.x)-0.65));
            float blink=1.-smoothstep(0.01,0.108,abs(mod(cameraTime.w+(kid?1.5:0.25),kid?3.6:4.1)-1.1));
            vec3 lid=mix(vec3(1.,0.853,0.74),vec3(0.21,0.093,0.102),lash);
            color=mix(color,lid,zone*blink);
            if(kid && pixel.y>56. && pixel.y<100. && abs(pixel.x)<36.) {
                float voice=max(0.,sin(cameraTime.w*12.0)*0.5+sin(cameraTime.w*18.0)*0.5);
                vec2 lips=(pixel-vec2(1.0,77.0))/vec2(19.,voice*13.+0.1);
                color=mix(color,vec3(0.68,0.18,0.16),1.-smoothstep(0.86,1.,length(lips)));
            }
        }
        color=color*pigment+coordinates.z*0.032;
        if (mode==13 && coordinates.w>0.5 && abs(pixel.x)<41.0 && abs(pixel.y)<52.0){
            vec2 pos=(pixel-vec2(1.0,22.0))*vec2(0.108,0.078);
            float shadow=clamp(1.0-length(pos-vec2(0.43,0.32)),0.,1.);
            float glint=clamp(1.0-length((pos+vec2(0.24,0.19))*2.48),0.,1.);
            color=color*(1.-shadow*vec3(0.10,0.23,0.24))+glint*vec3(0.14,0.105,0.09);
        }
        color*=mix(vec3(1.),vec3(1.03,0.90,0.80),evening);
    } else if (mode == 11) {
        color=texture(paint,coordinates.xy).rgb;
        if (coordinates.w>0.5) color=expression(coordinates.xy*2048.0,color,paint);
        float skin=coordinates.w*step(color.b*1.035,color.r);
        color=color*mix(pigment,vec3(1.03,1.015,1.00),skin*0.97)+vec3(0.1,0.095,0.05)*coordinates.z;
    } else if (mode == 4) color = sky();
    else if (mode == 2) color = sea();
    else if (mode == 3) color = falls();
    else if (mode == 0 || mode == 7 || mode == 10) color = surface();
    else if (mode == 8) {
        vec4 plant = texture(paint,coordinates.xy);
        if (plant.a < 0.53) discard;
        color = mix(plant.rgb*pigment,atmosphere,coordinates.z);
    }
    if (mode == 0 || mode == 6 || mode == 7 || mode == 10 || mode == 1) {
        float depth = texture(sunlight, sunSpace.xy).r - sunSpace.z;
        float shade = clamp((depth - 0.010) * 110.0, 0.0, 1.0);
        vec3 cool = color*vec3(0.54,0.63,0.86)+vec3(0.036,0.059,0.083);
        color=mix(color,cool,shade*0.88);
    }
    color = color * vec3(1.005,1.0,0.99) + vec3(0.012,0.017,0.022);
    outputColor = vec4(color, 1.0);
}
