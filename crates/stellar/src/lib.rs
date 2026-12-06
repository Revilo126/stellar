//! Stellar engine

pub mod prelude {
    pub use stellar_app::{
        app::App,
        base::{BasePlugin, First, Last, Startup, Update},
        plugins::Plugin,
    };
    pub use stellar_derive::ScheduleLabel;
    pub use stellar_gpu::prelude::*;
    pub use stellar_input::prelude::*;
    pub use stellar_log::{LogLevel, LogPlugin};
    pub use stellar_window::prelude::*;

    pub use fent_ecs::prelude::*;
    pub use log::*;
}

#[cfg(test)]
mod test {

    use crate::prelude::*;

    #[test]
    fn base_window() {
        App::default()
            .add_plugin(BasePlugin)
            .add_plugin(LogPlugin::debug())
            .add_plugin(WindowPlugin::default())
            .add_plugin(GpuPlugin)
            .run();
    }
}
