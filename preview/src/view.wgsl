struct Vertex { @builtin(position) position: vec4f, @location(0) tint: vec3f }
@group(0) @binding(0) var<uniform> camera: mat4x4f;
@vertex fn vs(@location(0) p:vec3f,@location(1) tint:vec3f)->Vertex {
 var o:Vertex;
 o.position=camera*vec4f(p,1.);
 o.tint=tint;
 return o;
}
@fragment fn fs(v:Vertex)->@location(0) vec4f {
 let fog=smoothstep(33.,72.,1./v.position.w);
 return vec4f(mix(v.tint,vec3f(.54,.77,.89),fog),1.);
}
