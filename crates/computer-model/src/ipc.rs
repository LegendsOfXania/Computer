use minicbor::{Decode, Decoder, Encode};

include!(concat!(env!("OUT_DIR"), "/ipc.rs"));

pub trait Transport {
    fn send(&self, request: Vec<u8>) -> impl Future<Output = Result<Vec<u8>, String>>;
}

async fn call<T, A, R>(transport: &T, id: u32, arguments: A) -> Result<R, String>
where
    T: Transport,
    A: Encode<()>,
    R: for<'bytes> Decode<'bytes, ()>,
{
    let request = minicbor::to_vec((id, arguments)).map_err(text)?;
    let response = transport.send(request).await?;
    let mut decoder = Decoder::new(&response);
    let result: Result<R, String> = decoder.decode().map_err(text)?;
    end(&decoder)?;

    result
}

fn open(decoder: &mut Decoder<'_>) -> Result<u32, String> {
    match decoder.array().map_err(text)? {
        Some(2) => decoder.u32().map_err(text),
        _ => Err("malformed IPC call".to_owned()),
    }
}

fn args<'bytes, A: Decode<'bytes, ()>>(decoder: &mut Decoder<'bytes>) -> Result<A, String> {
    let arguments = decoder.decode().map_err(text)?;
    end(decoder)?;

    Ok(arguments)
}

fn reply<R: Encode<()>>(result: &R) -> Result<Vec<u8>, String> {
    minicbor::to_vec(result).map_err(text)
}

fn end(decoder: &Decoder<'_>) -> Result<(), String> {
    if decoder.position() == decoder.input().len() {
        Ok(())
    } else {
        Err("trailing CBOR data".to_owned())
    }
}

fn text(error: impl core::fmt::Display) -> String {
    error.to_string()
}