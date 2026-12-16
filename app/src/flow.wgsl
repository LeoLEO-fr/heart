struct Segment { start:vec4f, delta:vec4f, data:vec4f, gate:vec4f }
struct Cell { pos:vec4f, data:vec4f, state:vec4f }
struct Run { base:u32, len:u32 }
struct Route { first_run:u32, run_count:u32 }
@group(0) @binding(1) var<storage,read> segments:array<Segment>;
@group(0) @binding(2) var<storage,read_write> cells:array<Cell>;

@group(0) @binding(3) var<storage,read> runs:array<Run>;
@group(0) @binding(4) var<storage,read> routes:array<Route>;

@compute @workgroup_size(64)
fn advance(@builtin(global_invocation_id) id:vec3u){
    if id.x >= arrayLength(&cells) {return;}
    let state=cells[id.x].state;
    var dt=frame.flow.x;
    var o=u32(state.x);
    var t=state.y;
    var r=u32(state.z);
    let route=routes[u32(state.w)];
    let last=route.first_run+route.run_count-1u;
    while dt>0. {
        let s=segments[runs[r].base+o];
        var rate=mix(1.,frame.flow.y,s.gate.y);
        if s.gate.x==1.{rate=frame.flow.z;}
        if s.gate.x==2.{rate=frame.flow.w;}
        if rate<=0.{break;}
        let duration=s.delta.w/rate;
        if dt<(1.-t)*duration {t+=dt/duration;break;}
        dt-=(1.-t)*duration;
        t=0.;
        o+=1u;
        if o>=runs[r].len{
            if r<last {r+=1u;} else {r=route.first_run;}
            o=0u;
        }
    }
    let s=segments[runs[r].base+o];
    cells[id.x]=Cell(vec4f(s.start.xyz+s.delta.xyz*t,clamp(s.start.w*0.26,0.055,0.19)),
        vec4f(s.data.x+s.data.y*t,s.data.zw,s.gate.x),vec4f(f32(o),t,f32(r),state.w));
}
