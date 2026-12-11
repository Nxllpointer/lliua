#[derive(Default, Debug)]
pub struct Stacks<'ctx> {
    pub main: Vec<crate::value::Value<'ctx>>,
    pub under: Vec<crate::value::Value<'ctx>>,
}

impl<'ctx> Stacks<'ctx> {
    pub fn push(&mut self, value: crate::value::Value<'ctx>) {
        self.main.push(value);
    }

    pub fn pop(&mut self) -> Option<crate::value::Value<'ctx>> {
        self.main.pop()
    }

    pub fn push_under(&mut self, value: crate::value::Value<'ctx>) {
        self.under.push(value);
    }

    pub fn pop_under(&mut self) -> Option<crate::value::Value<'ctx>> {
        self.under.pop()
    }
}
