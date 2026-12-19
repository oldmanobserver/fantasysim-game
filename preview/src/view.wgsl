struct Frame {
 vp:mat4x4f, light:mat4x4f, inverse:mat4x4f,
 eye:vec4f, sun:vec4f, stream:vec4f
}
@group(0) @binding(0) var<uniform> f:Frame;
@group(0) @binding(1) var shadows:texture_depth_2d;
@group(0) @binding(2) var compare:sampler_comparison;
@group(0) @binding(3) var paint:texture_2d_array<f32>;
@group(0) @binding(4) var paint_sampler:sampler;
struct Vertex { @builtin(position) pos:vec4f, @location(0) world:vec3f, @location(1) tint:vec3f }
@vertex fn shadow(@location(0) p:vec3f)->@builtin(position) vec4f {
 return f.light*vec4f(p,1.);
}
@vertex fn vs(@location(0) p:vec3f,@location(1) tint:vec3f)->Vertex{
 var v:Vertex;
 v.pos=f.vp*vec4f(p,1.);
 v.tint=tint;
 v.world=p;
 if tint.x < -1.5 {
   v.tint.y=p.x;v.tint.z=p.y;
   v.pos=vec4f(p.xy,0.99999,1.);
   let w=f.inverse*v.pos;
   v.world=w.xyz/w.w;
 }
 if tint.x < -2.5 { v.pos=vec4f(p,1.); }
 return v;
}
fn visibility(p:vec3f)->f32{
 let lp=(f.light*vec4f(p,1.)).xyz;
 let uv=lp.xy*vec2f(0.5,-0.5)+0.5;
 let lit=textureSampleCompareLevel(shadows,compare,uv,lp.z-0.00026);
 return mix(lit,1.,smoothstep(0.87,1.,max(abs(lp.x),abs(lp.y))));
}
@fragment fn fs(v:Vertex)->@location(0) vec4f{
 let p=v.world;
 let uv=v.tint.yz;
 let dx=dpdx(uv);
 let dy=dpdy(uv);
 if f.stream.w>0.5 && v.tint.x < -1.5 && v.tint.x > -2.5 {
    let mode=i32(f.stream.w);
    let panel=(uv.x+1.)*1.5;
    let layer=clamp(i32(panel),0,2);
    let scale=select(2.,24.,mode>=5);
    var st=vec2f(fract(panel)-0.5,-uv.y*0.84375)*scale;
    if mode==2 {st=vec2f(-st.y,st.x);}
    if mode==3 {st=-st;}
    if mode==4 {st=vec2f(st.y,-st.x);}
    if mode==6 {st+=vec2f(0.5*scale*1.5*dx.x,0.);}
    let swatch=textureSampleGrad(paint,paint_sampler,st,layer,dx*vec2f(1.5,0.84375)*scale,dy*vec2f(1.5,0.84375)*scale);
    if abs(fract(panel)-0.5)>0.494{return vec4f(0.022,0.035,0.042,1.);}
    return vec4f(swatch.rgb,1.);
 }
 let ray=normalize(p-f.eye.xyz);
 let day=smoothstep(0.03,0.84,f.sun.y);
 let horizon=mix(vec3f(1.,0.52,0.28),vec3f(0.72,0.86,0.92),day);
 let zenith=mix(vec3f(0.22,0.19,0.39),vec3f(0.075,0.34,0.68),day);
 let sky=mix(horizon,zenith,smoothstep(-0.05,0.52,ray.y));
 let sun=max(dot(ray,f.sun.xyz),0.);
 let normal=normalize(cross(dpdy(p),dpdx(p)));
 if v.tint.x < -2.5 {return vec4f(mix(vec3f(0.009,0.032,0.036),vec3f(0.65,0.97,0.84),v.tint.y),1.);}
 if v.tint.x < -1.5 {
   return vec4f(sky+vec3f(1.,0.78,0.39)*(pow(sun,52.)*0.48+smoothstep(0.999,0.9993,sun)),1.);
 }
 let ambient=mix(vec3f(0.32,0.27,0.39),vec3f(0.45,0.53,0.62),day);
 let direct=mix(vec3f(1.45,0.55,0.18),vec3f(1.,0.89,0.67),day);
 let light=visibility(p);
 let shore=1.-smoothstep(0.27,0.54,p.y);
 var albedo=v.tint;
 if v.tint.x>1.5{
    let layer=(i32(round(v.tint.x))-2)%3;
    var coord=uv;
    var ddx=dx;
    var ddy=dy;
    if layer==2 && v.tint.x<4.5{
       let radius=max(uv.y,0.0001);
       coord.x=uv.x/radius;
       ddx.x=(dx.x-coord.x*dx.y)/radius;
       ddy.x=(dy.x-coord.x*dy.y)/radius;
    }
    albedo=textureSampleGrad(paint,paint_sampler,coord,layer,ddx,ddy).rgb;
    if v.tint.x>11.5{albedo*=vec3f(0.66,0.55,0.65);}
    else if v.tint.x>9.5{albedo*=vec3f(0.88,1.21,1.13);}
    let weather=0.95+0.045*sin(2.4*p.x+1.7*p.z+sin(p.y*3.))+0.035*cos(3.*p.y-1.5*p.z);
    albedo*=weather;
    if layer==0 && v.tint.x<4.5{
       let eave=select(1.92,4.32,abs(p.x)<1.38);
       let contact=1.-0.31*smoothstep(eave-0.22,eave,p.y);
       albedo*=contact*mix(vec3f(0.56,0.62,0.52),vec3f(1.),smoothstep(0.55,1.23,p.y));
    }
 }
 var color=mix(albedo,vec3f(0.78,0.57,0.32),shore)*(ambient+direct*light*max(0.,dot(normal,f.sun.xyz)));
 if v.tint.x<0. {
    let center=-8.+2.1*sin(p.z*0.23+f.stream.x)+1.7*sin(p.z*0.09+f.stream.x);
    let u=p.x-center;
    let z=p.z-f.eye.w*f.stream.z;
    let wave=sin(9.*z+2.*sin(3.7*u+z))+0.52*sin(15.*z+u*6.);
    let glint=smoothstep(1.12,1.51,wave);
    let edge=smoothstep(f.stream.y-0.65,f.stream.y+0.13,abs(u)+0.09*wave);
    color=mix(vec3f(0.018,0.23,0.32),vec3f(0.095,0.61,0.57),0.47+wave*0.12+edge*0.32);
    color=(color+vec3f(0.58)*(glint*0.59+edge*0.53))*(ambient+direct*light*0.6);
    color=mix(color,sky,0.28*pow(1.-abs(ray.y),4.));
 }
 let mist=select(smoothstep(22.,63.,distance(f.eye.xz,p.xz)), smoothstep(35.,100.,abs(p.z)),f.stream.w<0.);
 return vec4f(mix(color,sky,mist),1.);
}
