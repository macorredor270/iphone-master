//! Touch, keyboard and buttons for the phone, over the same USB tunnel as the live video.
//! iOS only honours these events while a display stream is running.

use idevice::core_device::{
    ButtonState, IndigoHidClient, UniversalHidServiceClient, TOUCHSCREEN_STATE_CONTACT,
    TOUCHSCREEN_STATE_RELEASE,
};
use idevice::{IdeviceError, ReadWrite};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::IosError;

const CONSUMER_PAGE: u64 = 0x0C;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// Position from 0 to 65535 on each axis of the portrait screen.
    Touch { down: bool, x: u16, y: u16 },
    /// HID keyboard usage.
    Key { usage: u8, down: bool },
    /// HID consumer-page usage.
    Button { usage: u16, down: bool },
}

/// HID consumer usage of a hardware button.
pub fn button_usage(name: &str) -> Option<u16> {
    Some(match name {
        "home" => 0x40,
        "lock" => 0x30,
        "volume_up" => 0xE9,
        "volume_down" => 0xEA,
        _ => return None,
    })
}

/// Linux key code of each HID usage from 0x04, in order (same mapping as the kernel's hid-input).
const EVDEV_BY_USAGE: [u8; 97] = [
    30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45,
    21, 44, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 28, 1, 14, 15, 57, 12, 13, 26, 27, 43, 43, 39, 40, 41,
    51, 52, 53, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 87, 88, 99, 70, 119, 110, 102, 104,
    111, 107, 109, 106, 105, 108, 103, 69, 98, 55, 74, 78, 96, 79, 80, 81, 75, 76, 77, 71, 72, 73,
    82, 83, 86,
];
const EVDEV_MODIFIERS: [u8; 8] = [29, 42, 56, 125, 97, 54, 100, 126];

/// HID usage for a Linux key code. Keys go by position, so the layout set on the iPhone applies.
pub fn key_usage(evdev: u32) -> Option<u8> {
    let find = |table: &[u8], first: u8| {
        let index = table.iter().position(|&code| u32::from(code) == evdev)?;
        Some(first + index as u8)
    };
    find(&EVDEV_BY_USAGE, 0x04).or_else(|| find(&EVDEV_MODIFIERS, 0xE0))
}

pub struct Control {
    pub(crate) touch: UniversalHidServiceClient<Box<dyn ReadWrite>>,
    pub(crate) indigo: IndigoHidClient<Box<dyn ReadWrite>>,
}

impl Control {
    /// Sends events in order until the sender is dropped.
    pub async fn run(mut self, mut events: UnboundedReceiver<Input>) -> Result<(), IosError> {
        let mut touching = false;
        while let Some(mut event) = events.recv().await {
            let mut next = None;
            // If the cable is slower than the mouse, only the newest position of a drag matters.
            // Where it started always matters: iOS tells gestures apart by that.
            while let Ok(newer) = events.try_recv() {
                if touching && superseded(event, newer) {
                    event = newer;
                } else {
                    next = Some(newer);
                    break;
                }
            }
            for event in [Some(event), next].into_iter().flatten() {
                if let Input::Touch { down, .. } = event {
                    touching = down;
                }
                self.send(event).await?;
            }
        }
        Ok(())
    }

    async fn send(&mut self, event: Input) -> Result<(), IosError> {
        let state = |down| {
            if down {
                ButtonState::Down
            } else {
                ButtonState::Up
            }
        };
        let sent: Result<(), IdeviceError> = match event {
            Input::Touch { down, x, y } => {
                let contact = if down {
                    TOUCHSCREEN_STATE_CONTACT
                } else {
                    TOUCHSCREEN_STATE_RELEASE
                };
                self.touch.send_touchscreen(contact, x, y, None).await
            }
            Input::Key { usage, down } => {
                self.indigo.send_keyboard(usage.into(), state(down)).await
            }
            Input::Button { usage, down } => {
                self.indigo
                    .send_button(CONSUMER_PAGE, usage.into(), state(down))
                    .await
            }
        };
        sent.map_err(|e| IosError::Protocol(format!("Control del iPhone: {e}")))
    }
}

fn superseded(old: Input, new: Input) -> bool {
    matches!(
        (old, new),
        (
            Input::Touch { down: true, .. },
            Input::Touch { down: true, .. }
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_linux_keys_to_hid_usages() {
        assert_eq!(key_usage(30), Some(0x04)); // A
        assert_eq!(key_usage(28), Some(0x28)); // Return
        assert_eq!(key_usage(14), Some(0x2A)); // Backspace
        assert_eq!(key_usage(39), Some(0x33)); // Ñ on a Spanish keyboard
        assert_eq!(key_usage(105), Some(0x50)); // Left
        assert_eq!(key_usage(96), Some(0x58)); // Keypad Enter
        assert_eq!(key_usage(86), Some(0x64)); // < >
        assert_eq!(key_usage(42), Some(0xE1)); // Left Shift
        assert_eq!(key_usage(0), None);
    }

    #[test]
    fn only_drag_positions_are_dropped() {
        let touch = |down| Input::Touch { down, x: 1, y: 1 };
        assert!(superseded(touch(true), touch(true)));
        assert!(!superseded(touch(true), touch(false)));
        assert!(!superseded(touch(false), touch(true)));
    }
}
