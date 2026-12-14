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
in vec2 vertexTexCoord;
in vec4 vertexColor;
in vec3 vertexNormal;

uniform mat4 viewProjection;
uniform mat4 joints[15];
uniform mediump vec4 contours[6];
uniform mediump vec4 gaze;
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
out highp vec3 sunSpace;

vec3 illuminate(vec3 normal, vec3 toEye) {
    float slope = abs(normal.y);
    float sun = abs(dot(normal, vec3(-0.49, 0.82, 0.30)));
    float light = 0.05 * slope + 0.32 * sun + 0.62 * smoothstep(0.36, 0.56, sun);
    if (mode == 1) light = max(light, 0.38 + 0.37 * slope);
    if (mode == 6) light = 0.26 + 0.74 * light;

    vec3 shade = mix(vec3(0.54, 0.68, 0.86), vec3(0.63, 0.54, 0.78), evening);
    vec3 warm = mix(vec3(1.13, 1.07, 0.94), vec3(1.19, 0.88, 0.63), evening);
    vec3 color = vertexColor.rgb * mix(shade, warm, light);
    color += (1.0 - light) * vec3(0.012, 0.045, 0.068);
    if (mode == 6) {
        float edge = 1.0 - abs(dot(normal, toEye));
        color += edge * edge * vec3(0.29, 0.24, 0.14) + vec3(0.016, 0.01, 0.01);
    }
    return color;
}

void main() {
    mat4 pose = poses[INSTANCE];
    vec3 position = vertexPosition;
    vec3 normal = vertexNormal;
    if (rigged) {
        if (mode==11) {
            if (abs(vertexColor.a*255.0-1.0)<0.5 && vertexTexCoord.x<0.5 && vertexPosition.z>0.08) {
                float jaw=(1.0-smoothstep(0.929,1.045,vertexPosition.y));
                position.y-=jaw*contours[5].y*0.0022;
                position.z+=jaw*contours[5].z*0.0016;
            }
            if (abs(vertexColor.a*255.0-1.0)<0.5 && vertexPosition.y<1.01 && abs(vertexPosition.x)>0.122) {
                float lock=1.0-smoothstep(0.785,1.005,vertexPosition.y);
                float side=sign(vertexPosition.x);
                position.z+=lock*(0.018*sin(cameraTime.w*4.1+side)+gaze.x*0.048*side);
                position.y+=lock*0.011*sin(cameraTime.w*3.4+side*1.55);
                position.x+=0.01*side*lock*sin(cameraTime.w*2.7);
            }
            float tail=clamp((-vertexPosition.z-0.12)*3.4,0.0,1.0);
            if (abs(vertexColor.a*255.0-6.0)<0.5) {
                tail=clamp((vertexPosition.x-0.13)*4.2,0.0,1.0);
                position.x+=0.085*tail;
            }else if(vertexColor.a>0.001) tail*=0.24;
            position.x+=tail*0.037*sin(cameraTime.w*4.8+position.z*8.0);
            position.y+=tail*0.029*sin(cameraTime.w*6.0+position.x*12.0);
        }
        mat4 joint = joints[vertexColor.a>0.5 ? 0 : int(min(vertexColor.a * 255.0 + 0.5, 14.0))];
        if (mode==11 && vertexColor.g>0.001) {
            mat4 secondary=joints[int(vertexColor.r*255.0+0.5)];
            joint=joint*(1.0-vertexColor.g)+secondary*vertexColor.g;
        }
        position = (joint * vec4(position, 1.0)).xyz;
        normal = mat3(joint) * normal;
    }
    vec3 world = (pose * vec4(position, 1.0)).xyz;
    float time = cameraTime.w;
    if (mode == 8) {
        float wind = sin(world.x * 1.3 + world.z * 0.64 - time * 2.13);
        world.x += vertexPosition.y * (0.068 * wind + 0.03 * sin(time * 3.6 + world.z));
    } else if (mode == 1) {
        float gust = sin(dot(world.xz, vec2(0.72, 0.49)) - time * 1.87);
        float flutter = sin(dot(world, vec3(1.4, 3.7, 1.2)) - time * 3.4);
        world.xz += vec2(0.048, 0.021) * (gust + 0.55 * flutter);
    }
    gl_Position = viewProjection * vec4(world, 1.0);
    sunSpace = vec3((world.xz+vec2(0.62,-0.39)*world.y)/180.0+0.5, world.y*0.03137255);
    vec3 offset = world - cameraTime.xyz;
    coordinates = vec4(0.0);
    pigment = vertexColor.rgb;
    atmosphere = mix(vec3(0.52, 0.848, 0.964), vec3(1.0, 0.654, 0.528), evening);

    if (mode == 11 || mode==12 || mode==13) {
        coordinates.xy=vertexTexCoord;
        float warmth=abs(dot(normal,vec3(-0.49,0.82,0.30)));
        float rim=1.0-abs(dot(normal,normalize(offset)));
        pigment=mix(vec3(0.89,0.91,1.02),vec3(1.06,1.034,1.0),smoothstep(0.21,0.64,warmth));
        pigment*=mix(vec3(1.0),vec3(1.08,0.86,0.77),evening);
        coordinates.z=rim*rim*rim;
        coordinates.w=abs(vertexColor.a*255.0-1.0)<0.5 ? 1.0 : 0.0;
        if (mode>=12 && coordinates.w>0.5) {
            vec3 center=mode==12 ? vec3(0.,0.943,-0.018) : vec3(0.,1.579,-0.015);
            vec3 softNormal=mat3(pose)*mat3(joints[1])*normalize(vertexPosition-center);
            vec3 light=normalize(vec3(-0.64,0.63,0.47));
            float sun=clamp(0.48+dot(softNormal,light)*0.47,0.0,1.0);
            pigment=mix(vec3(0.82,0.72,0.82),vec3(1.15,1.095,0.98),sun);
            pigment+=0.056*warmth;
            coordinates.z=0.0;
        }
    } else if (mode == 9) {
        coordinates.xy=vertexPosition.xz;
    } else if (mode == 8) {
        vec2 tile = vec2(mod(pose[0].w, 2.0), floor(pose[0].w * 0.5));
        coordinates.xy = tile * 0.5 + vec2(0.008) + vertexColor.xy * 0.484;
        coordinates.z = clamp((length(offset) - 10.0) * 0.007, 0.0, 0.78);
        pigment = mix(vec3(0.99,1.06,0.93),vec3(1.21,0.71,0.61),evening);
        pigment *= 0.85 + 0.18 * vertexPosition.y + pose[1].w;
    } else if (mode == 4) {
        gl_Position.z = gl_Position.w;
        vec3 ray = normalize(offset);
        coordinates.xy = vertexColor.rg;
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
        float haze = clamp((distanceToEye - 6.0) * 0.0069, 0.0, 0.84);
        pigment = mix(pigment, atmosphere, haze);
        if (mode == 7 || mode == 0 || mode == 10) {
            vec3 tint = vertexColor.rgb;
            bool field = tint.g > tint.r * 1.03 && tint.g > tint.b * 1.14;
            bool timber = tint.r > tint.b * 1.54 && tint.r > tint.g * 1.16;
            bool pale = tint.r > 0.70 && tint.r > tint.b && tint.g > 0.65 && (tint.b<0.81 || abs(normal.y)>0.95);
            bool deck = abs(normal.y) > 0.65;
            vec2 surface = deck ? world.xz : vec2(abs(normal.x) > 0.66 ? world.z : world.x, -world.y);
            coordinates.xy = surface * 0.14;
            coordinates.z = haze;
            coordinates.w = 0.0;
            if (vertexColor.a>0.5 && mode==0) {
                coordinates.w=floor(vertexColor.a*255.0+0.5)-200.0;
                if (coordinates.w==2.0) coordinates.xy=(abs(world.x)>37.0 ? surface.yx : surface)*vec2(0.24,0.32);
            } else if (mode == 10 || (pale && !timber)) {
                coordinates.w = 4.0;
                coordinates.xy = surface * (mode == 10 ? 0.12 : 0.24);
            } else if (field) {
                coordinates.w = 1.0;
                coordinates.xy = surface * 0.18;
            } else if (timber && tint.r < 0.97) {
                coordinates.w = 2.0;
                coordinates.xy = (deck && abs(world.x) > 37.0 ? surface.yx : surface) * vec2(0.21,0.32);
            } else if (tint.r > 0.32 && tint.r < 0.87 && abs(tint.g - tint.r) < 0.19 && abs(tint.b - tint.r) < 0.25) {
                coordinates.w = 3.0;
                coordinates.xy = surface * 0.136;
            }
            if (mode == 7 || mode == 10) {
                float lightPatch = sin(0.35*world.x+0.29*world.z)+sin(0.29*world.x-0.31*world.z);
                pigment *= mix(vec3(0.62,0.79,0.93),vec3(1.04,1.02,1.0),smoothstep(-1.75,-0.32,lightPatch));
            }
        }
    }
}
