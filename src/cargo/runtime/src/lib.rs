//! Runs an app that was released apart from Picco. It is WebAssembly: it reaches nothing but the functions below, its
//! memory has an end, and if it does not come back in time it is stopped. What it passes is checked here.

mod functions;
pub mod manifest;

use std::fmt;

use paperside_sdk::System;
use paperside_ui::app::Input;
use paperside_ui::canvas::{Canvas, Rect};
use wasmi::{
    Config, Engine, Instance, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, WasmParams, WasmResults,
};

/// How much an app may work before it has to come back, about a second on Picco.
const FUEL: u64 = 20_000_000;
const MEMORY: usize = 1024 * 1024;

/// Why an app does not run. The text is for the log: a person only hears that it has stopped.
#[derive(Debug)]
pub struct Stopped(pub String);

impl<E: fmt::Display> From<E> for Stopped {
    fn from(error: E) -> Self {
        Self(error.to_string())
    }
}

struct Host<C> {
    /// There is one only while the app draws.
    canvas: Option<C>,
    system: Box<dyn System>,
    /// What was written on the keyboard, until the app has taken it.
    typed: Option<String>,
    limits: StoreLimits,
}

/// An app that runs, and draws on a `C`.
pub struct Running<C> {
    store: Store<Host<C>>,
    instance: Instance,
}

impl<C: Canvas + 'static> Running<C> {
    pub fn start(wasm: &[u8], system: Box<dyn System>) -> Result<Self, Stopped> {
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, wasm)?;
        let limits = StoreLimitsBuilder::new()
            .memory_size(MEMORY)
            .table_elements(10_000)
            .instances(1)
            .memories(1)
            .tables(1)
            .trap_on_grow_failure(true)
            .build();
        let mut store = Store::new(&engine, Host { canvas: None, system, typed: None, limits });
        store.limiter(|host| &mut host.limits);
        store.set_fuel(FUEL)?;
        let mut linker = Linker::new(&engine);
        functions::define(&mut linker)?;
        let instance = linker.instantiate_and_start(&mut store, &module)?;
        let mut running = Self { store, instance };
        running.call::<(), ()>("start", ())?;
        Ok(running)
    }

    /// Returns whether the screen must be drawn again.
    pub fn input(&mut self, input: Input) -> Result<bool, Stopped> {
        if input == Input::Typed {
            // What was written before counts no more, also if the app has never asked for it.
            self.store.data_mut().typed = None;
        }
        Ok(self.call::<_, i32>("input", input.to_wire())? != 0)
    }

    pub fn draw(&mut self, canvas: C, screen: Rect) -> Result<C, Stopped> {
        let Rect { x, y, width, height } = screen;
        self.store.data_mut().canvas = Some(canvas);
        let result = self.call::<_, ()>("draw", (i32::from(x), i32::from(y), i32::from(width), i32::from(height)));
        let canvas = self.store.data_mut().canvas.take();
        result?;
        canvas.ok_or_else(|| Stopped("the canvas is gone".into()))
    }

    fn call<P: WasmParams, R: WasmResults>(&mut self, name: &str, values: P) -> Result<R, Stopped> {
        self.store.set_fuel(FUEL)?;
        let function = self.instance.get_typed_func::<P, R>(&self.store, name)?;
        Ok(function.call(&mut self.store, values)?)
    }
}
