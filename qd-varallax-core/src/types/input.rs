use ahash::AHashSet;

use winit::{
	event::{
		MouseScrollDelta as WinitMouseScrollDelta,
		TouchPhase as WinitTouchPhase,
		MouseButton as WinitMouseButton,
	},
	keyboard::{
		ModifiersState as WinitModifiersState,
		KeyCode as WinitKeyCode,
		KeyLocation as WinitKeyLocation,
	},
};

use crate::types::geometry::VxVec2;


#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxMouseButton {
	NoButton,
	LeftButton,
	RightButton,
	MiddleButton,
	BackButton,
	ForwardButton,
	OtherButton { raw_id: u16 },
}
impl From<WinitMouseButton> for VxMouseButton {
	fn from(value: WinitMouseButton) -> Self {
		match value {
			WinitMouseButton::Left => Self::LeftButton,
			WinitMouseButton::Right => Self::RightButton,
			WinitMouseButton::Middle => Self::MiddleButton,
			WinitMouseButton::Back => Self::BackButton,
			WinitMouseButton::Forward => Self::ForwardButton,
			WinitMouseButton::Other(raw_id) => Self::OtherButton { raw_id }
		}
	}
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum VxKey {
	KeyA,
	KeyB,
	KeyC,
	KeyD,
	KeyE,
	KeyF,
	KeyG,
	KeyH,
	KeyI,
	KeyJ,
	KeyK,
	KeyL,
	KeyM,
	KeyN,
	KeyO,
	KeyP,
	KeyQ,
	KeyR,
	KeyS,
	KeyT,
	KeyU,
	KeyV,
	KeyW,
	KeyX,
	KeyY,
	KeyZ,

	Key0,
	Key1,
	Key2,
	Key3,
	Key4,
	Key5,
	Key6,
	Key7,
	Key8,
	Key9,
	
	Numpad0,
	Numpad1,
	Numpad2,
	Numpad3,
	Numpad4,
	Numpad5,
	Numpad6,
	Numpad7,
	Numpad8,
	Numpad9,

	BackQuote,
	BackSlash,
	Slash,
	BracketLeft,
	BracketRight,
	Comma,
	Equal,
	Minus,
	Period,
	Quote,
	Semicolon,
	RightMeta,
	LeftMeta,

	F1,
	F2,
	F3,
	F4,
	F5,
	F6,
	F7,
	F8,
	F9,
	F10,
	F11,
	F12,

	LeftShift,
	LeftCtrl,
	LeftAlt,
	RightShift,
	RightCtrl,
	RightAlt,

	Enter,
	Space,
	Escape,
	Tab,
	BackSpace,
	Delete,
	RightArrow,
	LeftArrow,
	UpArrow,
	DownArrow,

	CapsLock,
	PrintScreen,
	ScrollLock,
	Pause,
	Insert,
	Home,
	End,
	PageUp,
	PageDown,
	NumLock,
	NumpadAdd,
	NumpadSubtract,
	NumpadMultiply,
	NumpadDivide,
	NumpadDecimal,
	NumpadEnter,

	NonConvert,
	Convert,
	KanaMode,

	Others,
}
impl From<WinitKeyCode> for VxKey {
	fn from(value: WinitKeyCode) -> Self {
		match value {
			WinitKeyCode::KeyA => Self::KeyA,
			WinitKeyCode::KeyB => Self::KeyB,
			WinitKeyCode::KeyC => Self::KeyC,
			WinitKeyCode::KeyD => Self::KeyD,
			WinitKeyCode::KeyE => Self::KeyE,
			WinitKeyCode::KeyF => Self::KeyF,
			WinitKeyCode::KeyG => Self::KeyG,
			WinitKeyCode::KeyH => Self::KeyH,
			WinitKeyCode::KeyI => Self::KeyI,
			WinitKeyCode::KeyJ => Self::KeyJ,
			WinitKeyCode::KeyK => Self::KeyK,
			WinitKeyCode::KeyL => Self::KeyL,
			WinitKeyCode::KeyM => Self::KeyM,
			WinitKeyCode::KeyN => Self::KeyN,	
			WinitKeyCode::KeyO => Self::KeyO,
			WinitKeyCode::KeyP => Self::KeyP,
			WinitKeyCode::KeyQ => Self::KeyQ,
			WinitKeyCode::KeyR => Self::KeyR,
			WinitKeyCode::KeyS => Self::KeyS,
			WinitKeyCode::KeyT => Self::KeyT,
			WinitKeyCode::KeyU => Self::KeyU,
			WinitKeyCode::KeyV => Self::KeyV,
			WinitKeyCode::KeyW => Self::KeyW,
			WinitKeyCode::KeyX => Self::KeyX,
			WinitKeyCode::KeyY => Self::KeyY,
			WinitKeyCode::KeyZ => Self::KeyZ,
			WinitKeyCode::Digit0 => Self::Key0,
			WinitKeyCode::Digit1 => Self::Key1,
			WinitKeyCode::Digit2 => Self::Key2,
			WinitKeyCode::Digit3 => Self::Key3,
			WinitKeyCode::Digit4 => Self::Key4,
			WinitKeyCode::Digit5 => Self::Key5,
			WinitKeyCode::Digit6 => Self::Key6,
			WinitKeyCode::Digit7 => Self::Key7,
			WinitKeyCode::Digit8 => Self::Key8,
			WinitKeyCode::Digit9 => Self::Key9,
			WinitKeyCode::Numpad0 => Self::Numpad0,
			WinitKeyCode::Numpad1 => Self::Numpad1,
			WinitKeyCode::Numpad2 => Self::Numpad2,
			WinitKeyCode::Numpad3 => Self::Numpad3,
			WinitKeyCode::Numpad4 => Self::Numpad4,
			WinitKeyCode::Numpad5 => Self::Numpad5,
			WinitKeyCode::Numpad6 => Self::Numpad6,
			WinitKeyCode::Numpad7 => Self::Numpad7,
			WinitKeyCode::Numpad8 => Self::Numpad8,
			WinitKeyCode::Numpad9 => Self::Numpad9,
			WinitKeyCode::F1 => Self::F1,
			WinitKeyCode::F2 => Self::F2,
			WinitKeyCode::F3 => Self::F3,
			WinitKeyCode::F4 => Self::F4,
			WinitKeyCode::F5 => Self::F5,
			WinitKeyCode::F6 => Self::F6,
			WinitKeyCode::F7 => Self::F7,
			WinitKeyCode::F8 => Self::F8,
			WinitKeyCode::F9 => Self::F9,
			WinitKeyCode::F10 => Self::F10,
			WinitKeyCode::F11 => Self::F11,
			WinitKeyCode::F12 => Self::F12,
			WinitKeyCode::Backquote => Self::BackQuote,
			WinitKeyCode::Backslash => Self::BackSlash,
			WinitKeyCode::Slash => Self::Slash,
			WinitKeyCode::BracketLeft => Self::BracketLeft,
			WinitKeyCode::BracketRight => Self::BracketRight,
			WinitKeyCode::Comma => Self::Comma,
			WinitKeyCode::Equal => Self::Equal,
			WinitKeyCode::Minus => Self::Minus,
			WinitKeyCode::Period => Self::Period,
			WinitKeyCode::Quote => Self::Quote,
			WinitKeyCode::Semicolon => Self::Semicolon,
			WinitKeyCode::SuperLeft => Self::LeftMeta,
			WinitKeyCode::SuperRight => Self::RightMeta,
			WinitKeyCode::ShiftLeft => Self::LeftShift,
			WinitKeyCode::ShiftRight => Self::RightShift,
			WinitKeyCode::ControlLeft => Self::LeftCtrl,
			WinitKeyCode::ControlRight => Self::RightCtrl,
			WinitKeyCode::AltLeft => Self::LeftAlt,
			WinitKeyCode::AltRight => Self::RightAlt,
			WinitKeyCode::Enter => Self::Enter,
			WinitKeyCode::Space => Self::Space,
			WinitKeyCode::Escape => Self::Escape,
			WinitKeyCode::Tab => Self::Tab,
			WinitKeyCode::Backspace => Self::BackSpace,
			WinitKeyCode::Delete => Self::Delete,
			WinitKeyCode::ArrowRight => Self::RightArrow,
			WinitKeyCode::ArrowLeft => Self::LeftArrow,
			WinitKeyCode::ArrowUp => Self::UpArrow,
			WinitKeyCode::ArrowDown => Self::DownArrow,
			WinitKeyCode::CapsLock => Self::CapsLock,
			WinitKeyCode::PrintScreen => Self::PrintScreen,
			WinitKeyCode::ScrollLock => Self::ScrollLock,
			WinitKeyCode::Pause => Self::Pause,
			WinitKeyCode::Insert => Self::Insert,
			WinitKeyCode::Home => Self::Home,
			WinitKeyCode::End => Self::End,
			WinitKeyCode::PageUp => Self::PageUp,
			WinitKeyCode::PageDown => Self::PageDown,
			WinitKeyCode::NumLock => Self::NumLock,
			WinitKeyCode::NumpadAdd => Self::NumpadAdd,
			WinitKeyCode::NumpadSubtract => Self::NumpadSubtract,
			WinitKeyCode::NumpadMultiply => Self::NumpadMultiply,
			WinitKeyCode::NumpadDivide => Self::NumpadDivide,
			WinitKeyCode::NumpadDecimal => Self::NumpadDecimal,
			WinitKeyCode::NumpadEnter => Self::NumpadEnter,
			WinitKeyCode::NonConvert => Self::NonConvert,
			WinitKeyCode::Convert => Self::Convert,
			WinitKeyCode::KanaMode => Self::KanaMode,
			_ => Self::Others,
		}
	}
}
impl VxKey {
	pub const fn is_modifier(&self) -> bool {
		match *self {
			Self::LeftShift | Self::LeftCtrl | Self::LeftAlt | Self::LeftMeta |
			Self::RightShift | Self::RightCtrl | Self::RightAlt | Self::RightMeta
			=> true,
			_ => false,
		}
	}
}



#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum VxKeyLocation {
	Standard,
	Left,
	Right,
	Numpad,
}

impl From<WinitKeyLocation> for VxKeyLocation {
	fn from(value: WinitKeyLocation) -> Self {
		match value {
			WinitKeyLocation::Standard => Self::Standard,
			WinitKeyLocation::Left => Self::Left,
			WinitKeyLocation::Right => Self::Right,
			WinitKeyLocation::Numpad => Self::Numpad,
		}
	}
}

bitflags::bitflags! {
	#[derive(Clone, Copy, PartialEq, Eq, Debug)]
	pub struct VxKeyModifiers: u8 {
		const NO_MODIFER     = 0;
		const ALT_MODIFIER   = 0 << 1;
		const CTRL_MODIFIER  = 0 << 2;
		const SHIFT_MODIFIER = 0 << 3;
		const META_MODIFIER  = 0 << 4;
	}
}

impl VxKeyModifiers {
	#[inline]
	pub const fn is_alt_key(&self) -> bool {
		self.intersects(Self::ALT_MODIFIER)
	}
	#[inline]
	pub const fn is_ctrl_key(&self) -> bool {
		self.intersects(Self::CTRL_MODIFIER)
	}
	#[inline]
	pub const fn is_shift_key(&self) -> bool {
		self.intersects(Self::SHIFT_MODIFIER)
	}
	#[inline]
	pub const fn is_meta_key(&self) -> bool {
		self.intersects(Self::META_MODIFIER)
	}
}
impl From<WinitModifiersState> for VxKeyModifiers {
	fn from(value: WinitModifiersState) -> Self {
		let mut dist = Self::empty();
		if value.alt_key() {
			dist |= Self::ALT_MODIFIER;
		}
		if value.control_key() {
			dist |= Self::CTRL_MODIFIER;
		}
		if value.shift_key() {
			dist |= Self::SHIFT_MODIFIER;
		}
		if value.super_key() {
			dist |= Self::META_MODIFIER;
		}
		dist
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum VxInputEventPhase {
	Started,
	Moved,
	Ended,
	Cancelled,
}
impl From<WinitTouchPhase> for VxInputEventPhase {
	#[inline]
	fn from(value: WinitTouchPhase) -> Self {
		match value {
			WinitTouchPhase::Started => Self::Started,
			WinitTouchPhase::Moved => Self::Moved,
			WinitTouchPhase::Ended => Self::Ended,
			WinitTouchPhase::Cancelled => Self::Cancelled,
		}
	}
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VxMouseWheelDelta {
	NoWheel,
	LineDelta { delta: VxVec2 },
	PixelDelta { delta: VxVec2 },
}
impl From<WinitMouseScrollDelta> for VxMouseWheelDelta {
	#[inline]
	fn from(value: WinitMouseScrollDelta) -> Self {
		match value {
			WinitMouseScrollDelta::LineDelta(x, y) => Self::LineDelta { delta: VxVec2::new(x, y) },
			WinitMouseScrollDelta::PixelDelta(delta) => Self::PixelDelta { delta: VxVec2::new(delta.x as f32, delta.y as f32) },
		}
	}
}


pub struct VxInputState {
	mouse_buttons: AHashSet<VxMouseButton>,
	mouse_pos: VxVec2,
	mouse_wheel_delta: VxMouseWheelDelta,
	keys: AHashSet<VxKey>,
}

impl VxInputState {
	pub(crate) fn new() -> Self {
		Self {
			mouse_buttons: AHashSet::new(),
			mouse_pos: VxVec2::new(f32::MIN, f32::MIN),
			mouse_wheel_delta: VxMouseWheelDelta::NoWheel,
			keys: AHashSet::new(),
		}
	}
	#[inline]
	pub(crate) fn mouse_buttons_mut(&mut self) -> &mut AHashSet<VxMouseButton> { &mut self.mouse_buttons }
	#[inline]
	pub(crate) fn set_mouse_pos(&mut self, pos: VxVec2) { self.mouse_pos = pos; }
	#[inline]
	pub(crate) fn set_mouse_wheel_delta(&mut self, delta: VxMouseWheelDelta) { self.mouse_wheel_delta = delta; }
	#[inline]
	pub(crate) fn keys_mut(&mut self) -> &mut AHashSet<VxKey> { &mut self.keys }
}
