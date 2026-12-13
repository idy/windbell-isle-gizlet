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
    vec2 spot = atlas - vec2(477.0, 1517.0);
    if (abs(spot.x)>221.0 || abs(spot.y)>168.0) return source;
    vec2 eye=vec2(abs(spot.x)-118.0,spot.y+sign(spot.x)*3.6);
    float location=clamp(eye.x/145.0+0.5,0.0,1.0);
    float top=contour(contours[0],location);
    float bottom=contour(contours[1],location);
    vec3 skin=vec3(1.0,0.875,0.804);
    if (eye.y< -81.0 && abs(eye.x)<66.0) {
        float delta=contour(contours[2],location);
        float pass=1.0-smoothstep(46.0,59.0,abs(eye.y+127.0));
        float area=pass*(1.0-smoothstep(42.0,65.0,abs(eye.x)));
        return mix(source,sampleFace(canvas,(atlas-vec2(0.0,0.68*area*delta))/2048.0).rgb,area);
    }
    if (abs(eye.x)<86.0 && eye.y<65.0) {
        float blink=1.0-smoothstep(0.03,0.87,gaze.z);
        float mask=1.0-smoothstep(0.82,1.0,length(eye/vec2(86.0,84.0)));
        float follow=1.0-smoothstep(0.64,1.0,length(eye/vec2(71.0,66.0)));
        float shift=clamp((top+bottom)*0.65,-9.0,9.0);
        vec2 uv=atlas-gaze.xy*vec2(22.0,16.0)*follow;
        uv.y+=mask*(eye.y*(0.94/clamp(gaze.z,0.38,1.12)-1.0)-shift);
        vec3 moving=sampleFace(canvas,uv/2048.0).rgb;
        vec3 color=mix(source,moving,mask);
        if (blink>0.001 && source.r>source.b*0.74) {
            float relax=mix(1.9*(top+bottom),2.0*top-5.0,emotion.w);
            float line=abs(eye.y-relax)-4.0+2.2*abs(eye.x)/63.0;
            float trim=brush(max(line,abs(eye.x)-57.0));
            vec3 lid=mix(skin,vec3(0.221,0.111,0.125),trim);
            color=mix(color,lid,blink*(1.0-smoothstep(60.0,80.0,length(eye*vec2(0.89,1.0)))));
        }
        return color;
    }
    vec2 lip=atlas-vec2(477.0,1633.0);
    float amount=emotion.y;
    if (abs(lip.x)<53.0 && abs(lip.y)<30.0) {
        float width=contours[5].x*1.86;
        float curve=lip.x/max(width,1.0);
        float phase=abs(curve)*mix(abs(curve),1.0,0.1+amount*0.65);
        float upper=contour(contours[3],phase)*1.91+5.6;
        float lower=max(upper,contour(contours[4],phase)*1.91+5.6);
        float edge=max(max(upper-lip.y,lip.y-lower),abs(lip.x)-width);
        vec3 color=mix(source,vec3(1.0,0.884,0.816),1.0-smoothstep(0.64,1.0,length(lip/vec2(54.0,29.0))));
        float outline=1.26+smoothstep(0.43,0.84,abs(curve))*0.8;
        color=mix(color,vec3(0.63,0.21,0.156),brush(edge-outline));
        vec3 inside=mix(vec3(0.59,0.145,0.125),vec3(1.,0.547,0.478),brush(5.0+curve*curve*8.0-lip.y));
        float talk=smoothstep(0.09,0.48,amount);
        return mix(source,mix(color,inside,brush(edge+1.48)),talk);
    }
    return source;
}
