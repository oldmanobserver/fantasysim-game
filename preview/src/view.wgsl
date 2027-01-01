struct Frame {
 vp:mat4x4f, light:mat4x4f, inverse:mat4x4f,
 eye:vec4f, sun:vec4f, stream:vec4f, wind:vec4f, focus:vec4f,
 // Shadows, shadow distance, foliage, grass. Buildings, people, water,
 // weather. Particles, lighting, edge filter, ambient occlusion.
 nature:vec4f, town:vec4f, effects:vec4f, climate:vec4f
}
@group(0) @binding(0) var<uniform> f:Frame;
@group(0) @binding(1) var shadows:texture_depth_2d;
@group(0) @binding(2) var compare:sampler_comparison;
@group(0) @binding(3) var paint:texture_2d_array<f32>;
@group(0) @binding(4) var paint_sampler:sampler;
struct Vertex { @builtin(position) pos:vec4f, @location(0) world:vec3f, @location(1) tint:vec3f, @location(2) smooth_normal:vec3f, @location(3) @interpolate(flat) below:u32 }
struct Plant {
 @location(2) root:vec4f,
 @location(3) pigment:vec4f,
 @location(4) rotation:vec4f
}
// Root-relative bend shared by the sun pass and the camera pass.
fn position(local:vec3f,plant:Plant)->vec3f{
 if plant.root.w==0. {return local;}
 if plant.root.w<0. {
    let corner=select(local,local.zyx,plant.pigment.w>0.);
    return select(plant.root.xyz,plant.pigment.xyz,corner>vec3f(0.));
 }
 let s=plant.rotation.x;
 let c=plant.rotation.y;
 var v=vec3f(local.x*c-local.z*s,local.y,local.z*c+local.x*s);
 let phase=dot(plant.root.xz,vec2f(0.41,0.18))+plant.rotation.z;
 let gust=0.74*sin(phase+f.wind.y*2.1)+0.26*sin(phase*1.87+f.wind.y*3.6);
 let bend=plant.pigment.w*max(local.y,0.)*gust*f.wind.x;
 v.x+=bend;
 v.z+=bend*0.32;
 return plant.root.xyz+plant.root.w*v;
}
@vertex fn shadow(@location(0) local:vec3f, plant:Plant)->@builtin(position) vec4f{
 return f.light*vec4f(position(local,plant),1.);
}
@vertex fn vs(@location(0) local:vec3f,@location(1) packed:vec3f,plant:Plant)->Vertex{
 var v:Vertex;
 let material=select(packed,plant.rotation.xyz,plant.root.w<0.);
 v.below=select(0u,1u,material.x>8000. && f.stream.w< -1.5);
 let tint=material-vec3f(f32(v.below)*8192.,0.,0.);
 let p=position(local,plant);
 v.pos=f.vp*vec4f(p,1.);
 v.tint=select(tint,tint*plant.pigment.xyz,plant.root.w>0.);
 v.smooth_normal=vec3f(0.);
 // Packed by meadow/view/smooth.rs. Decode before interpolation.
 if f.stream.w< -1.5 && tint.x>=64. && plant.root.w<=0.{
    let code=floor(tint/32.);
    v.tint=tint-code*32.;
    v.smooth_normal=(code-64.)/62.;
 }
 v.world=p;
 if tint.x < -1.5 {
   v.tint.y=p.x;v.tint.z=p.y;
   v.pos=vec4f(p.xy,0.99999,1.);
   let w=f.inverse*v.pos;
   v.world=w.xyz/w.w;
 }
 if tint.x < -2.5 { v.pos=vec4f(p,1.); }
 if tint.x <= -4. { v.tint=tint; }
 return v;
}
fn visibility(p:vec3f)->f32{
 let lp=(f.light*vec4f(p,1.)).xyz;
 let uv=lp.xy*vec2f(0.5,-0.5)+0.5;
 if f.stream.w< -1.5 && f.nature.x<0.5{return 1.;}
 let z=lp.z-0.00026;
 var lit=textureSampleCompareLevel(shadows,compare,uv,z);
 if f.stream.w< -1.5 {
    if f.nature.x<1.5 {lit=step(0.5,lit);}
    if f.nature.x>2.5 {
       let d=vec2f(0.86,-0.86)/vec2f(textureDimensions(shadows));
       lit=0.2*(lit+textureSampleCompareLevel(shadows,compare,uv+d,z)
                   +textureSampleCompareLevel(shadows,compare,uv-d,z)
                   +textureSampleCompareLevel(shadows,compare,uv+d.xx,z)
                   +textureSampleCompareLevel(shadows,compare,uv-d.xx,z));
    }
 }
 return mix(lit,1.,smoothstep(0.87,1.,max(abs(lp.x),abs(lp.y))));
}
@fragment fn fs(v:Vertex)->@location(0) vec4f{
 var pixel:vec4f;
 if f.stream.w< -1.5{pixel=vale(v);}else{pixel=shade(v);}
 // A moving cut follows the entire sightline, including a low orbit.
 // Dither only the transition rim so opaque depth ordering stays intact.
 if f.stream.w< -1.5 && f.focus.w<100. && v.tint.x> -1.5 {
   let aim=f.focus.xyz;
   let axis=f.eye.xyz-aim;
   let delta=v.world-aim;
   let span=max(0.1,length(axis));
   let t=clamp(dot(delta,axis)/(span*span),0.,1.);
   let radius=length(delta.xz-axis.xz*t);
   let descent=smoothstep(0.,4.,-f.focus.w);
   let grain_mask=fract(52.982*fract(dot(floor(v.pos.xy),vec2f(0.06711,0.00584))));
   if v.below==0u {
     let extent=descent*(6.+span*0.88);
     let fade=1.-smoothstep(extent-1.2,extent+0.15,radius);
     if descent>0. && grain_mask<fade*smoothstep(0.,0.65,-f.focus.w){ discard; }
     // Keep overhead decks and thick supporting trunks out of close,
     // downward inspections. Preserve the low walls around the target.
     if f.climate.y>0.5 && span>1.6 && span<8.1 && axis.y>span*0.48 && delta.y>0.72 && t>0.31 {
        let gap=length(delta-axis*t);
        let aperture=min(1.85,span*0.42);
        if grain_mask<1.-smoothstep(aperture,aperture+0.24,gap){discard;}
     }
     let foliage=v.tint.x>14.5 && v.tint.x<15.5;
     if foliage && t>0.006 && span<32. {
        let gap=length(delta-axis*t);
        let cover=(1.-smoothstep(0.35,1.8+0.07*span,gap))*(1.-smoothstep(19.,32.,span));
        if grain_mask<cover{discard;}
     }
   }else if f.focus.w>=0. && v.world.y< -2.5 {discard;}
 }
 if f.stream.w < -2.5 {
   return vec4f(vec3f(dot(pixel.rgb,vec3f(0.2126,0.7152,0.0722))),1.);
 }
 return pixel;
}
fn shade(v:Vertex)->vec4f{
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
 let night=smoothstep(17.,20.7,f.sun.w);
 let up=smoothstep(-0.05,0.52,ray.y);
 let stars=step(0.998,fract(sin(dot(floor(ray.xy*420.),vec2f(42.8,98.3)))*3173.32))*up;
 let sky=mix(mix(horizon,zenith,up),mix(vec3f(0.096,0.077,0.229),vec3f(0.007,0.011,0.045),up)+vec3f(stars),night);
 let sun=max(dot(ray,f.sun.xyz),0.);
 let normal=normalize(cross(dpdy(p),dpdx(p)));
 if v.tint.x <= -3.9 {return vec4f(-4.-v.tint.x,v.tint.yz,1.);}
 if v.tint.x < -2.5 {return vec4f(mix(vec3f(0.009,0.032,0.036),vec3f(0.65,0.97,0.84),v.tint.y),1.);}
 if v.tint.x < -1.5 {
   return vec4f(sky+vec3f(1.,0.78,0.39)*(1.-night)*(pow(sun,52.)*0.48+smoothstep(0.999,0.9993,sun)),1.);
 }
 let ambient=mix(vec3f(0.32,0.27,0.39),vec3f(0.45,0.53,0.62),day);
 let direct=mix(vec3f(1.45,0.55,0.18),vec3f(1.,0.89,0.67),day);
 let light=select(visibility(p),1.,f.wind.w>0.5);
 let shore=select(1.-smoothstep(0.27,0.54,p.y),0.,p.x< -36.);
 var albedo=v.tint;
 if v.tint.x>13.5 {
    let grit=sin(p.x*41.+sin(p.z*49.))*cos(p.z*37.+sin(p.x*29.));
    let across=abs(p.z-10.);
    let line=abs(p.x-0.9*sin(p.z*0.69-0.69));
    let path=max(line-0.48,1.-p.z);
    let road=max(max(across-1.44,abs(p.x+56.)-57.),4.63-abs(p.x+8.));
    let wear=1.-smoothstep(-0.13,0.09,min(path,road)+0.055*grit);
    let rut=1.-smoothstep(0.04,0.15,abs(across-0.83+0.025*sin(p.x*1.5)));
    let earth=vec3f(0.71,0.44,0.21)*(1.+0.065*grit-0.17*rut+0.043*sin(4.*p.z+p.x));
    albedo=mix(vec3f(0.19,0.43,0.095)+vec3f(uv.x),earth,select(wear,1.,v.tint.x>14.5));
 }else if v.tint.x>1.5{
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
 var color=mix(albedo,vec3f(0.78,0.57,0.32),select(shore,0.,f.stream.w < -1.5))*(ambient+direct*light*max(0.,dot(normal,f.sun.xyz)));
 if v.tint.x<0. {
    let center=-8.+(2.1*sin(p.z*0.23+f.stream.x)+1.7*sin(p.z*0.09+f.stream.x))*clamp((abs(p.z-10.)-3.)/7.,0.,1.);
    let u=p.x-center;
    let z=p.z-f.eye.w*f.stream.z;
    let wave=sin(9.*z+2.*sin(3.7*u+z))+0.52*sin(15.*z+u*6.);
    let glint=smoothstep(1.12,1.51,wave);
    let edge=smoothstep(f.stream.y-0.65,f.stream.y+0.13,abs(u)+0.09*wave);
    color=mix(vec3f(0.018,0.23,0.32),vec3f(0.095,0.61,0.57),0.47+wave*0.12+edge*0.32);
    color=(color+vec3f(0.58)*(glint*0.59+edge*0.53))*(ambient+direct*light*0.6);
    color=mix(color,sky,0.28*pow(1.-abs(ray.y),4.));
 }
 if f.wind.z>0.5 && abs(v.tint.x-14.)<0.01 && p.x>=-39.5 && p.x<=-22. {
    let d=abs(p.z-22.-1.2*sin((p.x+44.)*0.24));
    if d<1.62{color=mix(color,vec3f(0.023,0.975,0.67),select(0.46,0.97,d>1.47 || (d<0.055 && fract(p.x*0.5)<0.55)));}
 }
 if f.stream.w>=0. && p.y<1.6 && p.x< -36. && abs(p.z)<1.6 {let pool=0.35+0.33*cos(3.141593*p.x);color=albedo*(vec3f(0.22,0.21,0.31)+vec3f(1.,0.48,0.074)*pool);}
 let glass=distance(v.tint,vec3f(0.035,0.12,0.145))<0.002;
 let amber=distance(v.tint,vec3f(1.,0.52,0.088))<0.002 || distance(v.tint,vec3f(1.,0.60,0.14))<0.002;
 let magic=distance(v.tint,vec3f(0.011,0.99,0.982))<0.002;
 let lampX=abs(fract((p.x+40.-sign(p.z-10.)*(-5.))/12.)-0.5)*12.;
 let lampD=length(vec2f(lampX,abs(p.z-10.)-2.26));
 let lamplight=max(0.,1.-lampD/4.8)*select(0.,1.,p.x< -40. && p.x> -112. && p.y<5.7);
 let rim=1.-smoothstep(0.,0.45,abs(p.z-10.)-1.32);
 let lane=select(0.,rim,p.x<1. && p.x> -113. && p.y<3.);
 let moon=albedo*vec3f(0.108,0.161,0.34)*(0.6+0.44*abs(normal.y));
 let pools=albedo*vec3f(1.18,0.46,0.088)*lamplight*lamplight;
 let nocturne=select(moon+pools+lane*vec3f(0.076,0.055,0.057),color*vec3f(0.058,0.18,0.35),v.tint.x<0.);
 color=mix(color,nocturne,night);
 if night>0. && p.x< -39. && p.x> -113. {
   let line=abs(fract((p.x+48.35)/24.)-0.5)*24.;
   let d=length(vec2f(line,abs(p.z-10.)));
   color+=albedo*vec3f(0.64,0.24,0.067)*night*(1.-smoothstep(0.,4.,d));
 }
 if glass {color+=vec3f(1.82,0.63,0.089)*night*(0.9+0.1*sin(floor(p.x)*42.));}
 if amber {color+=vec3f(3.,1.28,0.18)*(night+0.18);}
 if magic {color=vec3f(0.05,1.68,2.4);}
 let mist=select(select(smoothstep(40.,103.,distance(f.eye.xz,p.xz)), smoothstep(35.,100.,abs(p.z)),f.stream.w<0.),smoothstep(122.,173.,distance(f.eye.xyz,p)),f.stream.w < -1.5);
 return vec4f(mix(color,sky,mist),1.);
}

// World-space brushwork stays fixed to terrain through camera rotation.
fn grain(c:vec2f)->f32{
 var q=fract(vec3f(c.xyx)*vec3f(0.1031,0.1030,0.0973));
 q+=dot(q,q.yzx+33.33);
 return fract((q.x+q.y)*q.z);
}
fn wash(p:vec2f)->f32{
 let b=floor(p);
 let u=fract(p);
 let w=u*u*(3.-2.*u);
 return mix(mix(grain(b),grain(b+vec2f(1.,0.)),w.x),mix(grain(b+vec2f(0.,1.)),grain(b+1.),w.x),w.y);
}
fn shingled(uv:vec2f,width:f32)->f32{
 let row=floor(uv.y);
 let q=vec2f(uv.x+0.5*fract(row*0.5)*2.,uv.y);
 let inset=0.5-abs(fract(q)-0.5);
 let edge=min(inset.x,inset.y);
 let detail=mix(0.61,1.04+0.16*grain(floor(q)),smoothstep(0.,0.096+width,edge));
 return mix(detail,1.,smoothstep(0.14,0.56,width));
}
// Rounded hand-cut blocks. A chipped, warm upper edge catches light
// across each course. Fade the relief before the joints become subpixel.
fn masonry(grid:vec2f,width:f32)->f32{
 let row=floor(grid.y);
 let q=vec2f(grid.x+0.5*row+0.29*grain(vec2f(row,3.)),grid.y);
 let cell=fract(q)-0.5;
 let edge=abs(cell)-vec2f(0.375,0.31);
 let sd=min(max(edge.x,edge.y),0.)+length(max(edge,vec2f(0.)))-0.106;
 let inset=1.-smoothstep(-0.035-width*0.38,0.021+width*0.38,sd);
 let face=0.84+0.26*grain(floor(q));
 let bevel=smoothstep(-0.16,-0.02,sd)*(cell.y-cell.x*0.43);
 return mix(mix(0.48,face+bevel*0.74,inset),1.,smoothstep(0.16,0.57,width));
}
@group(0) @binding(5) var glow:texture_2d<f32>;
// Distance to the road center, in a two-unit cell. A quarter circle
// joins two perpendicular ends tangentially. Crossings use their open arms.
fn wheel_path(q:vec2f,mask:u32)->f32{
    let x=select(0.,1.,(mask&1u)!=0u)-select(0.,1.,(mask&4u)!=0u);
    let z=select(0.,1.,(mask&2u)!=0u)-select(0.,1.,(mask&8u)!=0u);
    if abs(x*z)>0.5{return abs(length(q-vec2f(x,z))-1.);}
    if mask==0u{return length(q);}
    let east=select(4u,1u,q.x>0.);
    let north=select(8u,2u,q.y>0.);
    let a=select(length(q),abs(q.y),(east&mask)!=0u);
    let b=select(length(q),abs(q.x),(north&mask)!=0u);
    return min(a,b);
}
fn vale(v:Vertex)->vec4f{
 let p=v.world;
 let dp=dpdx(p);
 let dq=dpdy(p);
 let footprint=max(length(dp),length(dq));
 if v.tint.x<= -3.9{return vec4f(-4.-v.tint.x,v.tint.yz,1.);}
 let ray=normalize(p-f.eye.xyz);
 let mine=v.below==1u || (f.focus.w>100. && f.stream.z==1.);
 let bough=v.world.y>7.5 || (f.focus.w>100. && f.stream.z==2.);
 let dusk=select(smoothstep(16.,19.,f.sun.w),0.88,mine);
 let night=select(smoothstep(17.3,19.85,f.sun.w),0.63,mine);
 let up=smoothstep(-0.085,0.255,ray.y);
 let horizon=mix(mix(vec3f(0.73,0.817,1.),vec3f(0.79,0.34,0.25),dusk),vec3f(0.102,0.113,0.405),night);
 let zenith=mix(vec3f(0.04,0.285,0.91),vec3f(0.01,0.019,0.158),smoothstep(16.5,20.5,f.sun.w));
 let sky=mix(horizon,zenith,up);
 if v.tint.x< -1.5 {
   if mine{return vec4f(0.037,0.073,0.088,1.);}
   if f.town.w<0.5{return vec4f(sky,1.);}
   let cloud=ray.xz/(0.24+max(0.,ray.y));
   let w=wash(cloud*2.)+wash(cloud*5.)*0.46+wash(cloud*18.)*0.12;
   var vapour=w;
   if f.town.w>=2.{vapour+=wash(cloud*37.)*0.062;}
   if f.town.w>=3.{vapour+=wash(cloud*68.)*0.031;}
   let rim=wash(cloud*4.+vec2f(0.2,-0.24));
   let cotton=mix(vec3f(0.645,0.609,0.805),vec3f(1.14,1.018,0.917),smoothstep(0.34,0.87,rim*0.53+vapour*0.48));
   let cumulus=mix(cotton,horizon+0.12,night);
   let sun=pow(max(0.,dot(ray,f.sun.xyz)),72.);
   let stars=step(0.9984,grain(floor(cloud*130.)))*night*up;
   return vec4f(mix(sky,cumulus,smoothstep(0.813,1.002,vapour)*0.937)+sun*(1.-night)+stars,1.);
 }
 let soft=dot(v.smooth_normal,v.smooth_normal)>0.001;
 var n=normalize(cross(dq,dp));
 if soft{n=normalize(v.smooth_normal);}
 let uv=p.xz;
 var base=v.tint;
 let lamp=select(select(vec3f(1.,0.39,0.042),vec3f(1.,0.077,0.062),v.tint.x>19.05),vec3f(0.028,0.764,0.912),v.tint.x>19.15);
 if v.tint.x>21.5{
    let course=shingled(uv*vec2f(3.2,4.15),footprint*3.);
    let road=mix(vec3f(0.38,0.31,0.15),vec3f(0.54,0.49,0.43),v.tint.z)*course;
    return vec4f(mix(road,vec3f(0.138,0.899,0.395),0.41),1.);
 }
 if v.tint.x>19.5{
    if f.effects.x<0.5 && v.tint.x>20.5 {return vec4f(0.35,0.64,0.73,1.);}
    let glitter=wash(uv*12.+p.y*3.+f.eye.w*vec2f(0.26,0.59));
    let crest=pow(0.5+0.5*sin(18.*p.y+f.eye.w*4.+p.x*5.),3.);
    let jet=mix(vec3f(0.13,0.605,0.731),vec3f(1.),crest);
    let pool=mix(vec3f(0.014,0.20,0.255),vec3f(0.12,0.82,0.883),glitter);
    return vec4f(select(pool,jet,v.tint.x>20.5)*v.tint.y*(1.-0.34*night),1.);
 }else if v.tint.x>18.5 {
   base=lamp;
 }else if v.tint.x>17.5 {
   let style=i32(round(v.tint.z));
   var roof=vec3f(0.65,0.136,0.046);
   switch(style){
     case 1:{roof=vec3f(0.074,0.19,0.32);}
     case 2:{roof=vec3f(0.043,0.32,0.25);}
     case 3:{roof=vec3f(0.265,0.092,0.232);}
     case 4:{roof=vec3f(0.64,0.32,0.078);}
     default:{}
   }
   if distance(p,f.eye.xyz)>24.+f.town.x*28.{
      base=roof*v.tint.y;
   }else{
   let along=select(p.x,p.z,abs(n.x)>abs(n.z));
   let course=p.y*6.;
   let column=along*5.5+0.5*(floor(course)%2.);
   let lap=fract(column)-0.5;
   let tile=shingled(vec2f(along*5.5,course+lap*lap*0.36),footprint*5.);
   let clay=mix(grain(floor(vec2f(column,course))),0.52,smoothstep(0.038,0.12,footprint));
   let glaze=wash(vec2f(along*24.,course*0.95)+clay);
   roof*=1.+(glaze-0.44)*0.38*(1.-smoothstep(0.028,0.074,footprint));
   roof*=mix(vec3f(0.76,0.66,0.72),vec3f(1.21,1.38,1.16),clay);
   roof*=1.+(0.09-0.55*lap*lap)*(1.-smoothstep(0.02,0.11,footprint));
   base=roof*v.tint.y*tile*(0.84+0.26*fract(p.y*6.)*(1.-smoothstep(0.02,0.09,footprint)));
   }
 }else if v.tint.x>16.5{
   let gravel=wash(uv*1.5)*0.25+0.84;
   let scuff=mix(0.77+0.44*grain(floor(uv*21.)),1.,smoothstep(0.025,0.09,footprint));
   base=vec3f(0.61,0.368,0.164)*v.tint.y*gravel*scuff;
   if v.tint.z < -0.01 {
     let across = -v.tint.z - 0.02;
     let rut = 1.-smoothstep(0.018,0.085+footprint,abs(across-0.45));
     let flecks = wash(uv*13.);
     let shoulder = smoothstep(0.67,1.04,across+(flecks-0.5)*0.21);
     base=mix(base*(1.-0.26*rut),vec3f(0.172,0.294,0.049)*(0.43+flecks),shoulder);
   }
   if v.tint.z>0.01 && v.tint.z<0.49 {
     let q=fract(uv*0.5)*2.-1.;
     let mask=u32(round(v.tint.z*40.))-1u;
     let tracks=wheel_path(q,mask)+0.142*(wash(uv*1.78)-0.5);
     let rut=1.-smoothstep(0.018,0.094+footprint,abs(tracks-0.412));
     let worn=1.-smoothstep(0.04,0.17,footprint);
     base*=1.-0.29*rut*worn;
     let flecks=wash(uv*13.);
     let verge=smoothstep(0.67,0.98,tracks+(flecks-0.5)*0.32);
     base=mix(base,vec3f(0.172,0.294,0.049)*(0.43+flecks),verge);
   }
   if v.tint.z>0.5{
     let paving=uv*vec2f(3.2,4.15)+0.28*vec2f(wash(uv*3.),wash(uv*4.));
     let stone=grain(floor(paving+vec2f(floor(paving.y)*0.5,0.)));
     base=mix(vec3f(0.31,0.302,0.346),vec3f(0.65,0.47,0.315),stone)*v.tint.y*gravel*masonry(paving,footprint*3.5);
     base*=0.76+0.35*wash(paving*3.)+0.13*wash(uv*0.82);
     base*=0.84+0.29*wash(paving*9.)+0.08*wash(paving*2.36);
   }
 }else if v.tint.x>15.5{
   let broad=wash(uv*0.078);
   let turf=wash(uv*vec2f(0.55,0.86));
   let fleck=wash(uv*vec2f(4.,9.));
   let band=clamp(broad*0.68+turf*0.34+v.tint.z*0.29-0.09,0.,1.);
   base=mix(vec3f(0.058,0.222,0.048),vec3f(0.485,0.604,0.093),band*band)*v.tint.y;
   if v.tint.z>1.5{
       let field=mix(vec3f(0.185,0.366,0.054),vec3f(0.989,0.605,0.097),smoothstep(1.96,2.45,v.tint.z));
       let furrow=sin(uv.x*5.7+uv.y*1.78+broad*3.);
       base=field*(0.81+0.29*turf+0.08*furrow);
   }
   // Short directional strokes gather in clumps and taper into the hills.
   if f.nature.w>=1.{
   let twist=uv.x+0.41*uv.y+turf*0.23;
   let cut=wash(vec2f(twist*44.,uv.y*13.)+fleck*2.);
   let near=1.-smoothstep(0.015,0.032*f.nature.w,footprint);
   let blade=mix(0.5,cut,near);
   base*=1.+(smoothstep(0.35,0.72,blade)-0.48)*near*0.31;
   base+=vec3f(0.125,0.084,0.016)*near*smoothstep(0.73,0.94,cut);
   base*=0.75+0.36*fleck+0.08*turf+0.1*blade;
   base+=vec3f(0.13,0.047,0.006)*smoothstep(0.51,0.94,turf)*blade;
   }
 }else if v.tint.x>14.5{
   // Four scales of broken color, locked to the crown in world space.
   let sprig=vec2f(p.x+p.z*0.73,p.y-p.z*0.54+p.x*0.22)+vec2f(wash(p.xz*9.),wash(p.zy*9.))*0.094;
   let mass=wash(sprig*3.7);
   let spray=wash(sprig*vec2f(11.,16.)+mass);
   var cut=0.5;
   if f.nature.z>=1.{cut=wash(sprig*vec2f(29.,47.)+spray);}
   let falloff=smoothstep(0.035,0.05+0.05*f.nature.z,footprint);
   let leaf=mix(cut,0.5,falloff);
   let dapples=smoothstep(0.34,0.72,0.42*mass+0.34*spray+0.24*leaf);
   var shadow=vec3f(0.007,0.064,0.043);
   var tip=vec3f(0.128,0.332,0.083);
   switch(i32(round(v.tint.z))){
      case 1:{shadow=vec3f(0.045,0.14,0.014);tip=vec3f(0.54,0.72,0.062);}
      case 2:{shadow=vec3f(0.013,0.094,0.029);tip=vec3f(0.32,0.545,0.048);}
      case 3:{shadow=vec3f(0.24,0.06,0.011);tip=vec3f(0.99,0.59,0.036);}
      case 4:{shadow=vec3f(0.35,0.066,0.159);tip=vec3f(1.,0.55,0.68);}
      default:{}
   }
   let broken=smoothstep(0.48,0.68,0.52*leaf+0.48*spray);
   let moss=0.12+0.56*dapples+0.16*broken;
   base=mix(shadow,tip,moss)*v.tint.y*(0.78+0.47*leaf);
   base+=vec3f(0.16,0.112,0.018)*broken*dapples*v.tint.y;
 }else if v.tint.x>1.5{
   base=textureSampleGrad(paint,paint_sampler,v.tint.yz,(i32(round(v.tint.x))-2)%3,dp.xz,dq.xz).rgb;
 }else if soft{
   base*=0.945+0.09*wash(p.xz*26.+p.y*39.);
 }else if v.tint.x>=0. {
   let h=select(p.x,p.z,abs(n.x)>abs(n.z));
   let local=vec2f(h,p.y);
   var brush=(uv+p.y*vec2f(0.29,0.79))*5.;
   if abs(n.y)<0.65 {
      // Grain runs up timber, shorter strokes across limewashed walls.
      let oak=v.tint.r>v.tint.g*1.65 && v.tint.r<0.45;
      brush=local*select(vec2f(8.,14.),vec2f(56.,3.5),oak);
      let foundation=mix(vec3f(0.59,0.58,0.57),vec3f(1.),smoothstep(0.54,1.02,p.y));
      base*=foundation;
      if distance(v.tint,vec3f(0.37,0.35,0.29))<0.003 ||
          distance(v.tint,vec3f(0.57,0.51,0.40))<0.003 ||
          distance(v.tint,vec3f(0.32,0.30,0.29))<0.003 {
          let ashlar=local*vec2f(2.72,5.24);
          let mortar=masonry(ashlar+0.089*wash(ashlar*2.),footprint*4.);
          base*=mortar*mix(vec3f(0.84,0.79,0.83),vec3f(1.08,1.06,1.03),wash(local*1.4));
      }
   }
   base*=0.82+0.31*wash(brush)+0.04*wash(brush*0.26);
   if mine && distance(v.tint,vec3f(0.344,0.245,0.165))<0.002 {
     base=vec3f(0.42,0.32,0.32)*shingled(uv*vec2f(1.6,2.4),footprint*2.)*(0.74+0.42*wash(uv*6.));
   }
   if bough && distance(v.tint,vec3f(0.247,0.097,0.042))<0.002{
     let groove=wash(local*vec2f(8.,0.77)+wash(local*1.1)*1.7);
     base*=0.49+0.93*groove;
   }
 }
 // Broken sunlight from broad bands of cloud shadow.
 var sunwash=0.48;
 if f.town.w>0.{sunwash=wash(uv*0.053+vec2f(0.013,0.009)*f.eye.w);}
 let shade=visibility(p)*(0.72+0.34*smoothstep(0.12,0.69,sunwash));
 let fill=mix(vec3f(0.266,0.302,0.433),vec3f(0.347,0.40,0.565),max(n.y,0.));
 let direct=mix(vec3f(1.29,1.048,0.74),vec3f(1.73,0.58,0.17),dusk);
 let wrap=select(select(0.,0.34,soft),0.45,v.tint.x>14.5 && v.tint.x<15.5);
 let diffuse=shade*max((dot(n,f.sun.xyz)+wrap)/(1.+wrap),0.);
 let bounce=(1.-abs(n.y))*vec3f(0.225,0.142,0.068);
 // Sunlight through the outside of a crown, especially on the riverbank.
 let foliage=v.tint.x>14.5 && v.tint.x<15.5;
 if foliage && f.effects.y>0. {
   let halo=pow(1.-abs(clamp(dot(n,ray),-1.,1.)),2.);
   base*=1.+halo*vec3f(0.71,0.46,0.12)*shade;
 }
 var color=base*mix(fill+bounce+direct*diffuse,vec3f(0.14,0.19,0.515)*(0.78+abs(n.y)*0.32),night);
 if soft{
   let rim=pow(1.-clamp(dot(n,-ray),0.,1.),3.);
   let key=0.14+0.86*max(0.,dot(n,f.sun.xyz));
   color+=base*(1.-night)*vec3f(0.24,0.185,0.115)*(0.32+rim*key);
 }
 if v.tint.x>17.05 && v.tint.x<17.5 && dusk>0. {
    let a=round((v.tint.x-17.)*10.)*1.5707963;
    let across=fract(uv*0.5)*2.-1.;
    let dist=length(across-vec2f(-cos(a),-sin(a))*0.81);
    let fade=1.-smoothstep(0.68,1.,max(abs(across.x),abs(across.y)));
    color+=vec3f(0.96,0.35,0.049)*fade*dusk/(1.+4.*dist*dist);
 }
 if v.tint.x<0.{
    // Short broken strokes running across the current, with a broad reflected sky.
    let t=f.eye.w;
    let bend=wash(uv*0.54+vec2f(0.,-0.17)*t);
    let line=uv*vec2f(1.28,6.8)+vec2f(0.16,-0.54)*t+vec2f(0.13,1.36)*bend;
    let swell=wash(line);
    var ripple=0.5;
    if f.town.z>0.5{ripple=wash(line*vec2f(2.41,2.13)+vec2f(0.,1.)*t+0.58*swell);}
    if f.town.z>2.5{ripple=mix(ripple,wash(line*4.31+vec2f(0.29,0.97)*t),0.18);}
    let wave=0.57*swell+0.43*ripple;
    let stream=mix(vec3f(0.003,0.069,0.101),vec3f(0.012,0.396,0.292),0.41*wave+0.59*bend);
    let fresnel=pow(1.-abs(ray.y),3.);
    color=mix(stream,sky,fresnel*(0.13+0.44*wave));
    color*=mix(0.34+shade*0.64,0.23,night);
    // Broken green reflections where a reach bends close to either bank.
    if p.y<0.5 && f.town.z>=2.{
        let bank=-21.+6.*sin(p.z*0.071)+2.7*cos(p.z*0.153);
        let width=3.7+0.73*sin(p.z*0.19)+0.62*cos(p.z*0.069);
        let rim=smoothstep(0.36,1.04,abs(p.x-bank)/width+0.18*(wave-0.5));
        let reflected=mix(vec3f(0.015,0.062,0.058),vec3f(0.196,0.32,0.087),bend*wave);
        color=mix(color,reflected*shade,0.69*rim*(1.-night));
    }
    let glint=smoothstep(0.69,0.92,wave)*(1.-smoothstep(0.092,0.27,footprint));
    color+=mix(vec3f(0.96,0.94,0.786),vec3f(0.75,0.24,0.04),night)*glint*(0.16+0.84*bend);
 }
 let glass=distance(v.tint,vec3f(0.035,0.12,0.145))<0.002;
 let amber=distance(v.tint,vec3f(1.,0.52,0.088))<0.002 || distance(v.tint,vec3f(1.,0.60,0.14))<0.002;
 if glass{
   let window=vec2f(select(p.x,p.z,abs(n.x)>abs(n.z)),p.y);
   let lead=window*vec2f(6.,5.);
   let lattice=min(abs(fract(lead.x+lead.y)-0.5),abs(fract(lead.x-lead.y)-0.5));
   color+=vec3f(0.09,0.125,0.196)*max(0.,1.-night)*wash(window*12.);
   color+=vec3f(1.76,0.588,0.082)*select(smoothstep(16.7,19.1,f.sun.w),0.76,mine)*(0.86+0.23*grain(floor(uv)));
   color*=mix(mix(0.28,1.,smoothstep(0.01,0.093,lattice)),0.88,smoothstep(0.027,0.063,footprint));
 }
 if amber{color+=vec3f(2.4,1.2,0.14)*(night+0.18);}
 if v.tint.x>18.5{
    color=lamp*mix(0.86,2.1,night)+night*vec3f(0.45,0.193,0.052);
 }
 if f.effects.y>0. && dusk>0.001 && all(abs(uv)<vec2f(95.75)){
    let spill=textureSampleLevel(glow,paint_sampler,clamp((uv+96.)/192.,vec2f(0.001),vec2f(0.999)),0.).rgb;
    let warm=spill*(0.11+base*0.74)*(1.-smoothstep(1.56,3.58,p.y));
    color+=warm*dusk;
    // Glancing reflections on the crowns of polished paving. Project the
    // sight line up to lamp height rather than sliding noise past the eye.
    if f.effects.y>1. && v.tint.x>=16.99 && v.tint.x<17.5 && v.tint.z>0.5 {
        let polish=wash(uv*vec2f(4.5,5.7));
        let trace=uv+ray.xz*min(3.4,0.98/max(0.12,-ray.y))*(0.67+0.52*polish);
        let reflected=textureSampleLevel(glow,paint_sampler,clamp((trace+96.)/192.,vec2f(0.001),vec2f(0.999)),0.).rgb;
        color+=reflected*dusk*(0.09+0.34*polish)*pow(1.-min(1.,abs(ray.y)),2.);
    }
    if soft && v.tint.x<1.5 {
        color+=base*dusk*(0.14*vec3f(0.82,0.67,0.85)+0.74*spill);
    }
 }
 if distance(v.tint,vec3f(0.011,0.99,0.982))<0.002{color=vec3f(0.05,1.68,2.4);}
 let depth=distance(p,f.eye.xyz);
 if mine{
   let dust=1.-exp(-(0.011+0.005*f.effects.x)*max(depth-8.,0.));
   let strata=wash(p.xz*1.87+p.y*vec2f(1.5,4.1));
   if v.tint.r<0.33 && v.tint.b>v.tint.r && v.tint.g<0.32 {
     color=base*vec3f(0.49,0.62,0.7)*(0.29+0.76*max(0.,n.y)+0.35*strata)*(0.57+0.52*wash(p.xz*10.+p.y*17.));
   }
   if p.y< -10.51 {color=vec3f(0.012,0.12,0.13)*(0.64+0.66*wash(p.xz*vec2f(3.,12.)));}
   let pool=smoothstep(0.,2.65,-7.46-p.y);
   color*=mix(vec3f(1.2,1.1,1.07),vec3f(0.23,0.47,0.57),pool);
   if f.effects.y>=2.{
     let local=textureSampleLevel(glow,paint_sampler,clamp((uv+96.)/192.,vec2f(0.001),vec2f(0.999)),0.);
     color+=local.rgb*base*0.08*(f.effects.y-1.);
   }
   return vec4f(mix(color,vec3f(0.037,0.073,0.088),dust),1.);
 }
 if bough{
    if foliage { color*=vec3f(0.28,0.59,0.75); color.b+=color.g*0.17; }
    let shafts=0.57+0.43*wash((p.xz+p.y*vec2f(0.48,0.16))*0.27);
    let fog=0.76*smoothstep(9.,67.,depth)+0.52*smoothstep(1.,11.,-p.y);
    let under=smoothstep(0.1,5.,-p.y);
    color*=mix(vec3f(0.87+0.26*shafts),vec3f(0.105,0.26,0.265),under);
    color=mix(color,mix(vec3f(0.094,0.26,0.267),zenith,night),min(0.93,fog*shafts));
 }
 let haze=0.41*smoothstep(33.,137.,depth)*(1.-smoothstep(0.24,0.9,-ray.y));
 let mist=smoothstep(148.,176.,depth);
 let ridge=mix(horizon,vec3f(0.259,0.339,0.663),0.68*(1.-night));
 let aerial=mix(color,mix(vec3f(0.326,0.424,0.734),zenith,night),haze);
 return vec4f(mix(aerial,ridge,mist),1.);
}

@group(0) @binding(0) var scene_image:texture_2d<f32>;
@group(0) @binding(1) var linear_filter:sampler;
struct Screen{ @builtin(position) pos:vec4f, @location(0) uv:vec2f }
@vertex fn fullscreen(@builtin(vertex_index) i:u32)->Screen{
 let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
 return Screen(vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.),uv);
}
@group(0) @binding(2) var scene_depth:texture_depth_2d;
@group(0) @binding(3) var<uniform> settings:Frame;

// Composite on the world only. Use virtual screen units so rain density
// stays independent of both desktop DPI and the internal render scale.
fn precipitation(uv:vec2f,amount:f32,snow:bool)->f32{
 let rate=select(8.5,1.7,snow);
 let t=settings.eye.w*rate;
 let size=vec2f(textureDimensions(scene_image));
 let density=16.+settings.effects.x*6.;
 let v=uv*vec2f(size.x/size.y,1.)*density;
 let grid=vec2f(v.x+0.21*v.y,v.y-t);
 let cell=floor(grid);
 let seed=grain(cell);
 if seed>0.33*amount{return 0.;}
 let local=fract(grid)-vec2f(0.16+0.68*grain(cell+12.),0.5);
 let radius=select(vec2f(0.026,0.30),vec2f(0.066),snow);
 return 1.-smoothstep(0.12,1.,length(local/radius));
}
fn view_z(at:vec2i,limit:vec2i)->f32{
 let z=textureLoad(scene_depth,clamp(at,vec2i(0),limit),0);
 // Mat4::perspective_rh in Camera::project, near 0.08 and far 175.
 return 14./(175.-174.92*z);
}
// Sum horizons on opposite sides so sloping planes cancel. Suppress
// unrelated surfaces at depth discontinuities, especially at the skyline.
fn horizon_pair(p:vec2i,axis:vec2i,limit:vec2i,z:f32,span:f32)->f32{
 let delta=vec2f(z)-vec2f(view_z(p+axis,limit),view_z(p-axis,limit));
 let slopes=clamp(delta/span,vec2f(-1.),vec2f(1.));
 let weight=1.-smoothstep(vec2f(0.42),vec2f(1.45),abs(delta));
 return clamp(dot(slopes,weight)-0.12,0.,1.);
}
fn contact(uv:vec2f)->f32{
 if settings.effects.w<0.5{return 0.;}
 let size=vec2i(textureDimensions(scene_depth));
 let limit=size-1;
 let p=vec2i(uv*vec2f(size));
 let z=view_z(p,limit);
 if z>78.{return 0.;}
 let step_size=z*0.822/f32(size.y);
 let a=i32(clamp(0.049/step_size,1.,6.));
 let b=i32(clamp(0.18/step_size,2.,14.));
 let small=f32(a)*step_size;
 let big=f32(b)*step_size*1.414;
 let close=horizon_pair(p,vec2i(a,0),limit,z,small)+horizon_pair(p,vec2i(0,a),limit,z,small);
 if settings.effects.w<1.5{return close*0.14*(1.-smoothstep(30.,60.,z));}
 let far=horizon_pair(p,vec2i(b,b),limit,z,big)+horizon_pair(p,vec2i(-b,b),limit,z,big);
 var ao=close*0.15+far*0.13;
 if settings.effects.w>2.5{
    let axis=vec2i(b,0);
    ao=ao*0.86+0.068*(horizon_pair(p,axis,limit,z,big)+horizon_pair(p,axis.yx,limit,z,big));
 }
 return ao*(1.-smoothstep(40.,78.,z));
}
@fragment fn resolve(s:Screen)->@location(0) vec4f{
 // Filter high contrast steps and scatter light around hot lanterns before UI.
 let d=1./vec2f(textureDimensions(scene_image));
 let c=textureSample(scene_image,linear_filter,s.uv).rgb;
 let q=vec2f(d.x,-d.y);
 let near=(textureSample(scene_image,linear_filter,s.uv+d*0.63).rgb+
           textureSample(scene_image,linear_filter,s.uv-d*0.63).rgb+
           textureSample(scene_image,linear_filter,s.uv+q*0.63).rgb+
           textureSample(scene_image,linear_filter,s.uv-q*0.63).rgb)*0.25;
 let contrast=length(c-near);
 let paint=mix(c,near,0.22*settings.effects.z*smoothstep(0.09,0.49,contrast));
 let spread=(textureSample(scene_image,linear_filter,s.uv+d*2.2).rgb+
             textureSample(scene_image,linear_filter,s.uv-d*2.2).rgb+
             textureSample(scene_image,linear_filter,s.uv+q*2.2).rgb+
             textureSample(scene_image,linear_filter,s.uv-q*2.2).rgb)*0.25;
 let light=max(vec3f(0.),near-0.64)*0.21+max(vec3f(0.),spread-0.48)*0.14;
 let vignette=1.-0.24*dot(s.uv-0.5,s.uv-0.5);
 let ao=contact(s.uv);
 let luminance=dot(paint,vec3f(0.2126,0.7152,0.0722));
 let pigment=mix(vec3f(luminance),paint,1.048);
 let bloom=max(vec3f(0.),spread-vec3f(0.61,0.57,0.56));
 // Cool reflected shadows, warm middle values and a soft highlight shoulder.
 let key=smoothstep(0.055,0.48,luminance);
 let split=mix(vec3f(0.98,0.96,1.086),vec3f(1.063,1.017,0.977),key);
 let mist=vec3f(0.013,0.008,0.022)*(1.-key);
 var exposed=pigment*split*(1.-ao)+(light+bloom*0.18)*settings.effects.y*0.5+mist;
 let storm=settings.climate.x;
 if settings.town.w>0. && storm!=0. && settings.focus.w>=0. {
    let amount=abs(storm);
    exposed*=1.-0.036*amount*settings.town.w;
    if settings.effects.x>0. {
       let drops=precipitation(s.uv,amount,storm<0.);
       exposed+=vec3f(drops*select(0.12,0.32,storm<0.));
    }
 }
 let peaks=max(vec3f(0.),exposed-0.72);
 let graded=exposed-peaks+peaks/(1.+peaks*1.58);
 return vec4f(max(vec3f(0.),graded)*vignette,1.);
}
