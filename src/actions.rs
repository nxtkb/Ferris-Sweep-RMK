use embassy_sync::signal::Signal;
use embassy_time::Timer;
use rmk::RawMutex;
use rmk::event::{
    ActionEvent, KeyboardEvent, KeyboardEventSource, PeripheralBatteryEvent,
    PeripheralConnectedEvent, publish_event_async,
};
use rmk::input_device::battery::current_battery_status;
use rmk::macros::processor;
use rmk::types::{action::Action, battery::BatteryStatus, keycode::HidKeyCode};

static BATTERY_REPORT: Signal<RawMutex, (Option<u8>, Option<u8>)> = Signal::new();

#[processor(subscribe = [ActionEvent, PeripheralBatteryEvent, PeripheralConnectedEvent])]
#[derive(Default)]
pub struct Controls {
    right_battery: Option<u8>,
    held_thumbs: u8,
    sleep_thumbs: u8,
}

impl Controls {
    async fn on_action_event(&mut self, event: ActionEvent) {
        let thumb = match event.keyboard_event.source {
            KeyboardEventSource::Key(p) if p.row == 3 && p.col == 3 => 1,
            KeyboardEventSource::Key(p) if p.row == 3 && p.col == 6 => 2,
            _ => 0,
        };
        if event.keyboard_event.pressed {
            self.held_thumbs |= thumb;
            self.sleep_thumbs = 0;
            return;
        }
        self.held_thumbs &= !thumb;
        if event.action == Action::User(15) {
            BATTERY_REPORT.signal((level(current_battery_status()), self.right_battery));
        } else if event.action == Action::User(16) {
            // Key releases count as activity in RMK, so wait for the layer thumbs.
            self.sleep_thumbs = self.held_thumbs;
            if self.sleep_thumbs == 0 {
                rmk::sleep::request_sleep();
            }
        } else if thumb != 0 && self.sleep_thumbs != 0 {
            self.sleep_thumbs &= !thumb;
            if self.sleep_thumbs == 0 {
                rmk::sleep::request_sleep();
            }
        }
    }

    async fn on_peripheral_battery_event(&mut self, event: PeripheralBatteryEvent) {
        if event.id == 0 {
            self.right_battery = level(event.state.0);
        }
    }

    async fn on_peripheral_connected_event(&mut self, event: PeripheralConnectedEvent) {
        if event.id == 0 && !event.connected {
            self.right_battery = None;
        }
    }
}

fn level(status: BatteryStatus) -> Option<u8> {
    match status {
        BatteryStatus::Available { level, .. } => level,
        BatteryStatus::Unavailable => None,
    }
}

#[embassy_executor::task]
pub async fn type_battery() {
    loop {
        let (left, right) = BATTERY_REPORT.wait().await;
        for (label, value) in [(HidKeyCode::L, left), (HidKeyCode::R, right)] {
            if label == HidKeyCode::R {
                tap(HidKeyCode::Space).await;
            }
            tap(label).await;
            tap(HidKeyCode::Equal).await;
            let Some(value) = value else {
                tap(HidKeyCode::Minus).await;
                continue;
            };
            let digits = [
                HidKeyCode::Kc0,
                HidKeyCode::Kc1,
                HidKeyCode::Kc2,
                HidKeyCode::Kc3,
                HidKeyCode::Kc4,
                HidKeyCode::Kc5,
                HidKeyCode::Kc6,
                HidKeyCode::Kc7,
                HidKeyCode::Kc8,
                HidKeyCode::Kc9,
            ];
            if value >= 100 {
                tap(HidKeyCode::Kc1).await;
            }
            if value >= 10 {
                tap(digits[(value / 10 % 10) as usize]).await;
            }
            tap(digits[(value % 10) as usize]).await;
        }
    }
}

async fn tap(code: HidKeyCode) {
    for pressed in [true, false] {
        publish_event_async(KeyboardEvent::keycode(code, pressed)).await;
        Timer::after_millis(15).await;
    }
}
