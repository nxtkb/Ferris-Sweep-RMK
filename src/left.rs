#![no_main]
#![no_std]

mod actions;

use defmt_rtt as _;
use panic_probe as _;
use rmk::macros::rmk_central;

#[rmk_central]
mod keyboard {
    #[register_processor]
    fn controls() -> crate::actions::Controls {
        spawner.spawn(crate::actions::type_battery().unwrap());
        crate::actions::Controls::default()
    }
}

#[unsafe(no_mangle)]
static NXRM_IMAGE: [u8; 12] = rmk::split::update::marker(0);
