use crate::{Host, State, host::Memory};
use js_sys::Uint8Array;
use tenchu_assets::{ReadAt, Result};
use wasm_bindgen::prelude::*;

type Callback<'a> = dyn FnMut(u32, u32, u32, u32, u32) -> std::result::Result<u32, JsValue> + 'a;

#[wasm_bindgen(module = "/src/runtime.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn instantiate(bytes: &[u8]) -> std::result::Result<JsValue, JsValue>;
    fn memory(instance: &JsValue) -> Uint8Array;
    #[wasm_bindgen(catch)]
    fn advance(
        instance: &JsValue,
        callback: &mut Callback<'_>,
        operation: u32,
    ) -> std::result::Result<(), JsValue>;
}

fn error(e: JsValue) -> String {
    e.as_string()
        .unwrap_or_else(|| format!("RFD runtime: {e:?}"))
}

pub struct Runtime<S> {
    instance: JsValue,
    ram: Uint8Array,
    source: std::marker::PhantomData<S>,
}

impl<S: ReadAt> Runtime<S> {
    pub async fn new() -> Result<Self> {
        let instance = instantiate(include_bytes!(concat!(env!("OUT_DIR"), "/game.wasm")))
            .await
            .map_err(error)?;
        let ram = memory(&instance);
        Ok(Self {
            instance,
            ram,
            source: std::marker::PhantomData,
        })
    }

    pub(crate) fn memory(&mut self) -> Memory<'_> {
        Memory(&self.ram)
    }

    pub fn run(&mut self, host: &mut Host<S>, operation: crate::Operation) -> Result<State> {
        let mut ram = Memory(&self.ram);
        let mut callback =
            |op, a, b, c, d| host.request(&mut ram, op, [a, b, c, d]).map_err(Into::into);
        advance(&self.instance, &mut callback, operation as u32).map_err(error)?;
        host.inspect(&ram)
    }
}
