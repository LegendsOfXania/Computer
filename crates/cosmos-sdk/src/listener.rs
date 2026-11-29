use std::any::Any;

pub struct Listener(pub fn(&dyn Any) -> Result<(), String>);

inventory::collect!(Listener);

pub fn listen(context: &dyn Any) -> Result<usize, String> {
    inventory::iter::<Listener>
        .into_iter()
        .try_fold(0, |count, Listener(register)| {
            register(context).map(|()| count + 1)
        })
}