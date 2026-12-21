@group(0) @binding(1) var heart_color:texture_2d<f32>;
@group(0) @binding(2) var heart_normal:texture_2d<f32>;
@group(0) @binding(3) var heart_surface:texture_2d<f32>;
@group(0) @binding(4) var heart_sampler:sampler;
struct Sky { @builtin(position) clip:vec4f, @location(0) uv:vec2f }
@vertex fn sky(@builtin(vertex_index) idx:u32)->Sky{
    let p=vec2f(f32((idx<<1u)&2u),f32(idx&2u))*2.-1.;
    return Sky(vec4f(p,1.,1.),p*vec2f(frame.eye.w,1.));
}
fn hash(p:vec2f)->f32{
    let v=fract(vec3f(p.xyx)*vec3f(.1031,.11369,.13787));
    let q=v+dot(v,v.yzx+19.19);
    return fract((q.x+q.y)*q.z);
}
@fragment fn background(i:Sky)->@location(0) vec4f{
    let r=length(i.uv);
    let dotgrid=1.-smoothstep(.012,.036,length(fract(i.uv*12.)-.5));
    let dark=mix(vec3f(0.,0.,0.),vec3f(.11,.11,.12),exp(-r*r*1.35));
    let light=mix(vec3f(.949,.949,.969),vec3f(.97,.97,.98),exp(-r*r*1.35));
    let col=mix(dark,light,frame.palette.x);
    let grid=mix(vec3f(.07,.08,.10),vec3f(-.05,-.05,-.05),frame.palette.x);
    return vec4f(col+grid*dotgrid+.009*(hash(i.clip.xy)-.5),1.);
}
struct Vertex {
    @location(0) p:vec4f, @location(1) n:vec4f, @location(2) anchor:vec4f, @location(3) attrs:vec4f
}
struct Out {
    @builtin(position) clip:vec4f, @location(0) p:vec4f, @location(1) n:vec4f, @location(2) attrs:vec4f,
    @location(3) selection:f32, @location(4) radius:f32
}
fn visible(c:f32)->bool{return frame.view.w<.5 || c==frame.view.z || c==0.;}
fn imported(mat:f32)->bool{return mat==12. || mat==16.;}
fn vessel(mat:f32)->bool{return mat>=13. && mat<=15.;}
// A common displacement field keeps the chamber landmarks, gated tracers,
// section and closed heart in the same cardiac phase.
fn contraction(p:vec3f)->vec2f {
    let vent=1.-smoothstep(-1.8,1.3,p.y);
    let weight=1.-smoothstep(0.,3.8,p.y);
    let shortening=weight*mix(frame.beat.x,frame.beat.y,vent);
    return vec2f(shortening,shortening*vent*.55);
}
fn twist_axis(p:vec3f,angle:f32)->vec3f {
    let radial=mat2x2f(cos(angle),sin(angle),-sin(angle),cos(angle))*p.xz;
    return vec3f(radial.x,p.y,radial.y);
}
fn strain(motion:vec2f)->vec3f {
    return vec3f(1.)-motion.x*vec3f(.72,.56,.8);
}
fn cardiac_position(p:vec3f,a:vec3f,motion:vec2f)->vec3f {
    return a+twist_axis(p-a,motion.y)*strain(motion);
}
@vertex fn organ(i:Vertex)->Out{
    let mat=round(i.p.w);
    let id=round(i.attrs.x);
    var p=i.p.xyz;
    let a=i.anchor.xyz;
    var normal=i.n;
    if imported(mat) {
        if mat==16. && i.anchor.w>0. {
            // Taper displacement at the annulus and cord insertions. Only
            // collagenous tissue near a valve participates in cusp motion.
            for(var j=4u;j<8u;j++){
                let valve=frame.landmarks[j];
                let d=p-valve.xyz;
                let outlet=j>=6u;
                let r=length(d*vec3f(1.,.86,.8))/valve.w;
                let free_edge=1.-smoothstep(.20,1.48,r);
                let opening=select(frame.beat.w,frame.beat.z,outlet);
                let lift=select(-.29,.19,outlet);
                p+=vec3f(d.x*.39,lift,-.10)*i.anchor.w*free_edge*opening;
            }
        }
        let motion=contraction(p);
        p=cardiac_position(p,a,motion);
        normal=vec4f(normalize(twist_axis(i.n.xyz,motion.y)/strain(motion)),i.n.w);
    }
    if vessel(mat) {
        // Illustrative arterial distension during ventricular ejection.
        let pulse=select(0.,frame.beat.y*.22,mat==13.);
        p=a+(p-a)*frame.options.x*(1.+pulse);
    }
    if mat==0. || (mat>=8. && mat<12.) {
        p=a+(p-a)*frame.options.x;
    }
    if mat>=1. && mat<=3. {
        let scale=select(frame.beat.y,frame.beat.x,id==0. || id==2.)*i.anchor.w;
        p=a+(p-a)*(1.-scale);
        p.y+=scale*.82;
    }
    if mat==4. {
        let outlet=id>=6.;
        let open=select(frame.beat.w,frame.beat.z,outlet);
        p=mix(p,a,open*.79)+vec3f(0.,select(-1.,1.,outlet)*open*i.anchor.w,0.);
    }
    var clip=frame.vp*vec4f(p,1.);
    if !visible(i.attrs.y) {clip=vec4f(2.,2.,2.,1.);}
    // A branch patch may span multiple named structures. Interpolate the
    // selection mask, since interpolating IDs can select unrelated anatomy.
    return Out(clip,vec4f(p,mat),normal,i.attrs,select(0.,1.,id==frame.view.y),i.anchor.w);
}
fn rotate(p:vec3f,ax:f32,ay:f32)->vec3f {
    let v=vec3f(p.x,cos(ax)*p.y-sin(ax)*p.z,sin(ax)*p.y+cos(ax)*p.z);
    return vec3f(cos(ay)*v.x+sin(ay)*v.z,v.y,cos(ay)*v.z-sin(ay)*v.x);
}
@vertex fn cell(i:Vertex,@location(4) pos:vec4f,@location(5) data:vec4f,@location(6) state:vec4f,@builtin(instance_index) index:u32)->Out{
    let k0=f32(index);
    let offset3=vec3f(hash(vec2f(k0,4.)),hash(vec2f(k0,5.)),hash(vec2f(k0,6.)))-.5;
    var p=pos.xyz+(i.p.xyz*.74+offset3*2.85)*pos.w;
    var normal=i.n.xyz;
    var o=data.x;
    var c=data.y;
    if frame.view.x==2. {
        let k=f32(index);
        let offset=hash(vec2f(k,3.));
        let angle=k*2.39996;
        let rho=pos.y;
        let travel=pos.x;
        let x=fract(offset+travel/30.)*30.-15.;
        let yz=vec2f(cos(angle),sin(angle))*rho*2.*frame.options.x;
        let turn=pos.z;
        p=vec3f(x,yz)+rotate(i.p.xyz,turn,angle+pos.w)*.34;
        normal=rotate(normal,turn,angle+pos.w);
        o=frame.options.z+frame.options.w*smoothstep(-5.,5.,x);
        c=0.;
    }
    // Map each gated transit to the corresponding opening on this cutaway.
    if frame.options.y>0. && data.w>0. {
        let left=data.y==1.;
        let atrium=frame.landmarks[select(0u,2u,left)].xyz;
        let ventricle=frame.landmarks[select(1u,3u,left)].xyz;
        let inlet=frame.landmarks[select(4u,5u,left)].xyz;
        let outlet=frame.landmarks[select(6u,7u,left)].xyz;
        let low=select(-2.55,-3.,left);
        let mid=select(-.65,-.5,left);
        let top=select(1.3,1.55,left);
        var center=mix(ventricle,outlet,clamp((pos.y-low)/(select(.45,.6,left)-low),0.,1.));
        if data.w==2. {
            center=mix(ventricle,inlet,clamp((pos.y-low)/(mid-low),0.,1.));
            if pos.y>mid { center=mix(inlet,atrium,clamp((pos.y-mid)/(top-mid),0.,1.)); }
        }
        // Particles waiting at a closed gate share a position. Grow the
        // tracer as it leaves the gate so the queue cannot cover the cusps.
        // Cap its apparent radius on close inspection and preserve the spread.
        let travel=select(pos.y-low,top-pos.y,data.w==2.);
        let origin=cardiac_position(center,vec3f(.6,.25,.35),contraction(center))
            +vec3f(0.,0.,.22)+offset3*pos.w*2.15;
        let depth=max(0.,(frame.vp*vec4f(origin,1.)).w);
        let radius=min(.056,.0048*depth)*smoothstep(.01,.38,travel);
        p=origin+i.p.xyz*radius;
    }
    var clip=frame.vp*vec4f(p,1.);
    let thin=index!=0u && pos.w>.13 && hash(vec2f(k0,9.))<.64;
    if frame.view.x!=2. && ((frame.options.y>0. && data.w==0.) || !visible(c) || thin || (frame.view.x==1. && pos.w<.14)){clip=vec4f(2.,2.,2.,1.);}
    return Out(clip,vec4f(p,7.),vec4f(normal,o),vec4f(-1.,c,i.attrs.zw),0.,0.);
}
fn blood(o:f32)->vec3f{
    return mix(vec3f(.082,.42,.99),vec3f(.98,.157,.21),o);
}
// Trim the low-detail cutaway per fragment. Sending individual vertices
// offscreen stretches triangles shared by large and small branches.
fn visible_wall(i:Out,front:bool)->bool {
    let p=i.p.xyz;
    let cut=frame.view.x==1. && (i.radius<.52 || (p.y<1.1 && abs(p.x)<5.4 && p.z>0.));
    return front && !cut;
}
@fragment fn wall_depth(i:Out,@builtin(front_facing) front:bool)->@location(0) vec4f {
    if !visible_wall(i,front) {discard;}
    return vec4f(0.);
}
@fragment fn shade(i:Out,@builtin(front_facing) front:bool)->@location(0) vec4f{
    let mat=round(i.p.w);
    let id=round(i.attrs.x);
    let uv=i.attrs.zw;
    let p=i.p.xyz;
    let v=normalize(frame.eye.xyz-p);
    var n=normalize(i.n.xyz);
    if dot(n,v)<0. {n=-n;}
    // Reconstruct the tangent frame from the GLB UV gradients, including mirrored islands.
    let dx=dpdx(p);
    let dy=dpdy(p);
    let du=dpdx(uv);
    let dv=dpdy(uv);
    if imported(mat) {
        let normal_tex=textureSampleLevel(heart_normal,heart_sampler,uv,0.).xyz*2.-1.;
        let s=cross(dy,n);
        let t=cross(n,dx);
        let tangent=s*du.x+t*dv.x;
        let bitangent=s*du.y+t*dv.y;
        let inv=inverseSqrt(max(1e-16,max(dot(tangent,tangent),dot(bitangent,bitangent))));
        n=normalize(n*normal_tex.z+(tangent*normal_tex.x+bitangent*normal_tex.y)*inv*.68);
    }
    let rim=pow(max(1.-abs(dot(n,v)),0.),2.3);
    let l=normalize(vec3f(-.48,.78,.62));
    let ndl=dot(n,l);
    let spec=pow(max(0.,dot(n,normalize(l+v))),32.);
    let o=i.n.w;
    var base=blood(o);
    var alpha=1.;
    var gloss=.39;
    let grain=hash(floor(p.xy*80.)+floor(p.z*25.));
    if imported(mat) {
        base=textureSampleLevel(heart_color,heart_sampler,uv,0.).rgb;
        let roughness=textureSampleLevel(heart_surface,heart_sampler,uv,0.).g;
        gloss=.32*(1.-roughness*.72);
        if mat==16. {
            // Color maps contain display-encoded values. Warm muscle, keep
            // the pale collagen detail and tint the shadow in deep recesses.
            let muscle=smoothstep(.04,.33,base.r-base.g)*(1.-i.radius);
            let tint=mix(vec3f(.99,.97,.94),vec3f(.92,.70,.73),muscle);
            let ambient=clamp(o,0.,1.);
            let soft_shadow=mix(vec3f(.34,.16,.17),vec3f(1.),ambient);
            let wrap=clamp((ndl+.32)/1.32,0.,1.);
            let diffuse=.33+.56*wrap+.17*abs(dot(n,v));
            // Broad sheen and a narrow, roughness-dependent wet highlight.
            // Suppress both on occluded surfaces to avoid glowing recesses.
            let half_dot=max(0.,dot(n,normalize(l+v)));
            let wet=pow(half_dot,mix(155.,52.,roughness));
            let shine=.075*spec+(.34-.18*roughness)*wet+.065*rim;
            var tissue=base*tint*diffuse*soft_shadow+ambient*ambient*shine;
            if frame.options.y>0. && frame.view.y<8. {
                let selected=frame.landmarks[u32(frame.view.y)];
                let center=cardiac_position(selected.xyz,vec3f(.6,.25,.35),contraction(selected.xyz));
                let emphasis=1.-smoothstep(.25,1.18,distance(p,center)/selected.w);
                tissue+=vec3f(.045,.076,.059)*emphasis;
            }
            return vec4f(tissue,1.);
        }
    }else if mat==0. || vessel(mat) {
        if !visible_wall(i,front) {discard;}
        alpha=.66+.29*rim;
        base*=.91;
        if vessel(mat) {
            // Wall fibres follow the vessel's local frame. Suppress fine
            // striations when a pixel spans multiple fibres.
            let angle=uv.x*6.2831853;
            let phase=angle*19.+2.2*sin(uv.y*2.+angle*3.)+uv.y*1.4;
            // The longitudinal UV coordinate measures distance from the
            // nearest end. Fade fibres where different vessel frames meet.
            let fade=(1.-smoothstep(.012,.055,length(dx)+length(dy)))
                *smoothstep(0.,max(.08,1.8*i.radius),uv.y);
            let fibers=fade*(.052*sin(phase)+.025*sin(phase*2.+uv.y*6.));
            let tissue=mix(vec3f(.17,.26,.52),vec3f(.77,.19,.155),o);
            base=mix(base,tissue,.58)+fibers+.035*fade*(grain-.5);
            base+=vec3f(.15,.084,.052)*rim;
            gloss=select(.27,.36,mat==14.);
            alpha=.69+.28*rim;
        }
    }else if mat==1. || mat==3.{
        let fibers=.04*sin(uv.y*310.+sin(uv.x*24.)*2.+uv.x*41.);
        base=mix(vec3f(.68,.122,.16),vec3f(.95,.29,.26),.45+.32*sin(uv.x*13.+uv.y*5.));
        base+=fibers+.08*(grain-.5);
        if mat==3.{base=vec3f(.91,.34,.31)+fibers;}
        gloss=.26;
    }else if mat==2.{
        base*=.65;
        gloss=.2;
    }else if mat==4. {
        base=vec3f(1.,.82,.57);
    }else if mat==5.{
        if !front {discard;}
        let fissure=abs(p.y-1.+.65*p.z-.28*abs(p.x));
        let seam=min(fissure,select(20.,abs(p.y-1.6+.14*p.x),id==8. && p.z>0.));
        base=vec3f(.53,.71,.815)+.06*grain;
        alpha=.07+.46*rim+.035*grain+.16*(1.-smoothstep(.02,.14,seam));
    }else if mat==6.{
        if !front{discard;}
        return vec4f(.32,.68,.86,.018+.23*rim*rim);
    }else if mat==7.{
        if frame.options.y>0. {
            // Keep the educational red/blue distinction against wet muscle.
            let tint=mix(base,vec3f(1.),.14);
            return vec4f(tint*(.74+.26*max(ndl,0.))+.16*spec,1.);
        }
        if frame.view.x!=2. {
            base=mix(base,vec3f(1.),.56);
            return vec4f(base+.15,1.);
        }
        base*=.92;
    }else{
        let u=uv.x*32.+.25*sin(uv.y*70.);
        let w=uv.y*24.+.14*sin(uv.x*100.);
        let line=smoothstep(.35,.5,max(abs(fract(u)-.5),abs(fract(w)-.5)));
        base=vec3f(.54,.155,.20)+.04*grain-.075*line;
        if mat>=10.{base=vec3f(.87,.41,.38)+.08*sin(uv.x*35.)+.06*grain;}
        gloss=.18;
    }
    var color=base*(.46+.56*max(ndl,0.)+.09*ndl)+gloss*spec+rim*vec3f(.18,.22,.25);
    if frame.view.z>0. && round(i.attrs.y)!=frame.view.z && i.attrs.y!=0.{
        color=mix(color,mix(vec3f(.07,.08,.10),vec3f(.93,.93,.95),frame.palette.x),.78);
        alpha*=.48;
    }
    if i.selection>0. && (mat<6. || vessel(mat)) {color+=i.selection*mix(vec3f(.10,.34,.62),vec3f(.16,.44,.75),frame.palette.x)*(.55+rim*2.);}
    return vec4f(color,alpha);
}
