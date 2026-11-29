use sysinfo::System;

pub struct SystemData {
    pub sys: System,
}

impl SystemData {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self { sys }
    }

    pub fn refresh(&mut self) {
        self.sys.refresh_all();
    }
}
