uniform mediump vec4 gaze;
#if __VERSION__ == 100
#define sampleFace texture2D
#else
#define sampleFace(samplerName,uv) textureLod(samplerName,uv,0.85)
#endif
uniform mediump vec4 emotion;
uniform mediump vec4 contours[6];

float contour(vec4 section,float along) {
    float stepAt=clamp(along,0.0,1.0)*3.0;
    vec4 offset=stepAt-vec4(0.0,1.0,2.0,3.0);
    vec4 basis=offset.yxxx*offset.zzyy*offset.wwwz;
    return dot(section*basis,vec4(-0.166667,0.5,-0.5,0.166667));
}

float brush(float distanceToEdge) {
    return 1.0-smoothstep(-1.2,1.2,distanceToEdge);
}

vec3 expression(vec2 atlas, vec3 source, sampler2D canvas) {
    vec2 spot = atlas - vec2(512.0, 1685.0);
    if (abs(spot.x)>345.0 || abs(spot.y)>266.0) return source;
    vec2 smileUv=(atlas*0.5+vec2(1024.0,1024.0))/2048.0;
    float joy=smoothstep(0.26,0.91,emotion.w);
    vec2 eye=vec2(abs(spot.x)-175.0,spot.y);
    float location=clamp(eye.x/190.0+0.5,0.0,1.0);
    if (eye.y< -132.0 && abs(eye.x)<126.0) {
        float delta=contour(contours[2],location);
        float pass=1.0-smoothstep(32.0,48.0,abs(eye.y+180.0));
        float area=pass*(1.0-smoothstep(70.0,112.0,abs(eye.x)));
        return sampleFace(canvas,(atlas-vec2(0.0,0.68*area*delta))/2048.0).rgb;
    }
    if (abs(eye.x)<170.0 && eye.y>=-132.0 && eye.y<111.0) {
        float openness=clamp(gaze.z/0.93,0.,1.16);
        if (openness<0.215) return sampleFace(canvas,smileUv).rgb;
        float top=contour(contours[0],location);
        float bottom=contour(contours[1],location);
        float center=mix(26.0,-7.0,openness);
        float shift=clamp((top+bottom)*0.55,-8.0,8.0)*openness;
        // Keep the entire lash inside the moving region. Leave the cheek and nose fixed.
        float mask=(1.0-smoothstep(114.0,141.0,abs(eye.x)))*smoothstep(-132.0,-116.0,eye.y)
                   *(1.0-smoothstep(86.0,99.0,eye.y));
        float follow=1.0-smoothstep(0.54,0.92,length(eye/vec2(110.,100.)));
        vec2 uv=atlas-gaze.xy*vec2(20.0,13.0)*follow*openness;
        float sampleY=(eye.y-center-shift)/openness-7.;
        uv.y+=mask*(clamp(sampleY,-127.,87.)-eye.y);
        vec3 moving=sampleFace(canvas,uv/2048.0).rgb;
        if (openness<0.275) {
            moving=mix(sampleFace(canvas,smileUv).rgb,moving,smoothstep(0.215,0.275,openness));
        }
        return moving;
    }
    vec2 lip=atlas-vec2(512.0,1851.0);
    if (joy>0.001 && abs(lip.x)<90.0 && abs(lip.y)<46.0) {
        float stretch=mix(0.22,1.,joy);
        vec2 opened=smileUv;
        opened.y+=(clamp(lip.y/stretch,-46.,46.)-lip.y)/4096.;
        return mix(source,sampleFace(canvas,opened).rgb,smoothstep(0.,0.07,joy));
    }
    float amount=emotion.y*(1.0-joy);
    if (abs(lip.x)<82.0 && abs(lip.y)<38.0) {
        float width=contours[5].x*2.72;
        float curve=lip.x/max(width,1.0);
        float phase=abs(curve)*mix(abs(curve),1.0,0.1+amount*0.65);
        float upper=contour(contours[3],phase)*1.91+5.6;
        float lower=max(upper,contour(contours[4],phase)*1.91+5.6);
        float edge=max(max(upper-lip.y,lip.y-lower),abs(lip.x)-width);
        vec3 color=mix(source,vec3(1.0,0.884,0.816),1.0-smoothstep(0.64,1.0,length(lip/vec2(80.0,37.0))));
        float outline=1.26+smoothstep(0.43,0.84,abs(curve))*0.8;
        color=mix(color,vec3(0.63,0.21,0.156),brush(edge-outline));
        vec3 inside=mix(vec3(0.59,0.145,0.125),vec3(1.,0.547,0.478),brush(5.0+curve*curve*8.0-lip.y));
        float talk=smoothstep(0.09,0.48,amount);
        return mix(source,mix(color,inside,brush(edge+1.48)),talk);
    }
    return source;
}
