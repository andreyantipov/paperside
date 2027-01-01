use std::time::Instant;
use wasmi::{Caller, Config, Engine, Linker, Module, Store};

pub fn run() {
    std::thread::Builder::new().stack_size(48 * 1024).spawn(test).unwrap();
}
fn test() {
    std::thread::sleep(std::time::Duration::from_secs(6));
    let wasm = include_bytes!("guest.wasm");
    let start = Instant::now();
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, &wasm[..]).unwrap();
    println!("SPIKE module {:?}", start.elapsed());
    let mut store = Store::new(&engine, 0usize);
    store.set_fuel(u64::MAX).unwrap();
    let mut linker = <Linker<usize>>::new(&engine);
    linker
        .func_wrap("paperside", "text", |mut caller: Caller<'_, usize>, _x: i32, _y: i32, ptr: u32, len: u32| {
            let memory = caller.get_export("memory").unwrap().into_memory().unwrap();
            let bytes = &memory.data(&caller)[ptr as usize..(ptr + len) as usize];
            let length = std::str::from_utf8(bytes).unwrap().len();
            *caller.data_mut() += length;
        })
        .unwrap();
    let start = Instant::now();
    let instance = linker.instantiate_and_start(&mut store, &module).unwrap();
    println!("SPIKE start {:?}", start.elapsed());
    let draw = instance.get_typed_func::<i32, ()>(&store, "draw").unwrap();
    for _ in 0..3 {
        let start = Instant::now();
        draw.call(&mut store, 9).unwrap();
        println!("SPIKE draw of 9 rows {:?}", start.elapsed());
    }
    let primes = instance.get_typed_func::<u32, u32>(&store, "primes").unwrap();
    let before = store.get_fuel().unwrap();
    let start = Instant::now();
    let count = primes.call(&mut store, 100_000).unwrap();
    let time = start.elapsed();
    println!("SPIKE primes {count} {time:?} fuel {}", before - store.get_fuel().unwrap());
    let memory = instance.get_memory(&store, "memory").unwrap().size(&store);
    println!("SPIKE memory {memory} pages, text {}", store.data());
}
