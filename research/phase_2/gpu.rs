//! Optional Linux CUDA driver benchmark. No dependency on CUDA for the engine.
//! SAFETY: fixed device 0, 64-bit Linux pointer ABI, buffers survive all launches
//! and copies. One padded exact multiple of 256. Every CUDA result is checked.
use std::{
    ffi::{c_void, CString},
    hint::black_box,
    ptr::null_mut,
    time::Instant,
};
type Ptr = *mut c_void;
#[link(name = "cuda")]
extern "C" {
    fn cuInit(a: u32) -> i32;
    fn cuDevicePrimaryCtxRetain(p: *mut Ptr, d: i32) -> i32;
    fn cuDevicePrimaryCtxRelease_v2(d: i32) -> i32;
    fn cuCtxSetCurrent(c: Ptr) -> i32;
    fn cuModuleLoadData(m: *mut Ptr, data: *const i8) -> i32;
    fn cuModuleGetFunction(f: *mut Ptr, m: Ptr, s: *const i8) -> i32;
    fn cuMemAlloc_v2(d: *mut u64, n: usize) -> i32;
    fn cuMemcpyHtoD_v2(d: u64, s: *const c_void, n: usize) -> i32;
    fn cuMemcpyDtoH_v2(d: Ptr, s: u64, n: usize) -> i32;
    fn cuLaunchKernel(
        f: Ptr,
        x: u32,
        y: u32,
        z: u32,
        b: u32,
        c: u32,
        d: u32,
        shared: u32,
        stream: Ptr,
        args: *mut Ptr,
        extra: *mut Ptr,
    ) -> i32;
    fn cuCtxSynchronize() -> i32;
    fn cuMemFree_v2(d: u64) -> i32;
    fn cuModuleUnload(m: Ptr) -> i32;
}
const PTX: &str = r#".version 7.0
.target sm_80
.address_size 64
.visible .entry interp(.param .u64 input,.param .u64 output){
.reg .b64 %rd<6>;
.reg .b32 %r<4>;
.reg .f64 %d<11>;
ld.param.u64 %rd1,[input];
ld.param.u64 %rd2,[output];
mov.u32 %r1,%ctaid.x;
mov.u32 %r2,%tid.x;
mad.lo.u32 %r3,%r1,256,%r2;
mul.wide.u32 %rd3,%r3,40;
mul.wide.u32 %rd4,%r3,8;
add.u64 %rd1,%rd1,%rd3;
add.u64 %rd2,%rd2,%rd4;
ld.global.f64 %d1,[%rd1];
ld.global.f64 %d2,[%rd1+8];
ld.global.f64 %d3,[%rd1+16];
ld.global.f64 %d4,[%rd1+24];
ld.global.f64 %d5,[%rd1+32];
sub.rn.f64 %d6,%d1,%d2;
sub.rn.f64 %d7,%d3,%d2;
sub.rn.f64 %d8,%d5,%d4;
mul.rn.f64 %d9,%d8,%d6;
div.rn.f64 %d10,%d9,%d7;
add.rn.f64 %d10,%d10,%d4;
st.global.f64 [%rd2],%d10;
ret;
}"#;
fn ok(n: i32) {
    assert_eq!(n, 0, "CUDA driver status");
}
fn main() {
    let v = std::fs::read_to_string("data/processed/phase_2/final/menus.csv").unwrap();
    let a: Vec<[f64; 5]> = v
        .lines()
        .skip(1)
        .map(|l| {
            let r: Vec<f64> = l.split(',').map(|z| z.parse().unwrap()).collect();
            [r[3], r[4], r[5], r[7], r[8].log10()]
        })
        .collect();
    let n = 1 << 20;
    let inputs: Vec<_> = a.into_iter().cycle().take(n).collect();
    assert_eq!(inputs.len(), n);
    let mut y = vec![0f64; n];
    let mut z = y.clone();
    let predict = |[t, a, b, u, v]: [f64; 5]| u + (v - u) * (t - a) / (b - a);
    let clock = Instant::now();
    for _ in 0..40 {
        for (b, &a) in y.iter_mut().zip(black_box(&inputs)) {
            *b = predict(a);
        }
        black_box(&y);
    }
    let cpu = clock.elapsed().as_secs_f64() / 40.;
    let clock = Instant::now();
    for a in &inputs {
        black_box(predict(black_box(*a)));
    }
    let single = clock.elapsed().as_secs_f64() / n as f64;
    unsafe {
        let clock = Instant::now();
        let (mut ctx, mut m, mut f) = (null_mut(), null_mut(), null_mut());
        ok(cuInit(0));
        ok(cuDevicePrimaryCtxRetain(&mut ctx, 0));
        ok(cuCtxSetCurrent(ctx));
        ok(cuModuleLoadData(
            &mut m,
            CString::new(PTX).unwrap().as_ptr(),
        ));
        ok(cuModuleGetFunction(
            &mut f,
            m,
            CString::new("interp").unwrap().as_ptr(),
        ));
        let (mut x, mut dst) = (0, 0);
        ok(cuMemAlloc_v2(&mut x, n * 40));
        ok(cuMemAlloc_v2(&mut dst, n * 8));
        let mut args = [(&mut x as *mut u64).cast(), (&mut dst as *mut u64).cast()];
        let setup = clock.elapsed().as_secs_f64();
        let mut launch = || {
            ok(cuLaunchKernel(
                f,
                (n / 256) as u32,
                1,
                1,
                256,
                1,
                1,
                0,
                null_mut(),
                args.as_mut_ptr(),
                null_mut(),
            ))
        };
        let clock = Instant::now();
        for _ in 0..40 {
            ok(cuMemcpyHtoD_v2(x, inputs.as_ptr().cast(), n * 40));
            launch();
            ok(cuMemcpyDtoH_v2(z.as_mut_ptr().cast(), dst, n * 8));
        }
        let full = clock.elapsed().as_secs_f64() / 40.;
        let clock = Instant::now();
        for _ in 0..40 {
            launch();
        }
        ok(cuCtxSynchronize());
        let resident = clock.elapsed().as_secs_f64() / 40.;
        let diff = z
            .iter()
            .zip(y)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max);
        assert!(diff < 1e-12);
        println!("batch,repeats,cpu_s,single_s,setup_s,gpu_copy_s,gpu_resident_s,max_delta");
        println!("{n},40,{cpu},{single},{setup},{full},{resident},{diff}");
        ok(cuMemFree_v2(x));
        ok(cuMemFree_v2(dst));
        ok(cuModuleUnload(m));
        ok(cuCtxSetCurrent(null_mut()));
        ok(cuDevicePrimaryCtxRelease_v2(0));
    }
}
