//! The crate-root names of the tools around live values (0.10.0).

pub use crate::widgets::checklist::CheckList;
pub use crate::widgets::device::{
    AccessButton, AccessState, DeviceAccess, DeviceFix, DeviceHeading, DevicePosition,
    use_device_heading, use_device_position,
};
pub use crate::widgets::legible::{LegibilitySwitch, provide_legibility};
pub use crate::widgets::logtail::{LogBuffer, LogTail};
pub use crate::widgets::qr::{QrCode, copy_text};
pub use crate::widgets::screen::{AwakeState, FullScreenButton, KeepAwake, use_keep_awake};
pub use crate::widgets::scrubber::Scrubber;
pub use crate::widgets::sound::{Cue, SoundControls, SoundCues, SoundState, Tone};
