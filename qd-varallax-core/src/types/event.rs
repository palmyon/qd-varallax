
use winit::window::WindowId as WinitWindowId;

use crate::{
	abstracts::abstract_window::VxWindowBuilder,
	types::{
		geometry::{
			VxSize,
			VxVec2
		},
		input::{
			VxInputEventPhase,
			VxKey,
			VxKeyLocation,
			VxKeyModifiers,
			VxMouseButton,
			VxMouseWheelDelta
		},
		style::VxThemeMode
	}
};


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VxWidgetMouseEvent {
	local_pos: VxVec2,
	absolute_pos: VxVec2,

	mouse_button: VxMouseButton,
	key_modifiers: VxKeyModifiers,
}
impl VxWidgetMouseEvent {
	#[inline]
	pub(crate) fn new(local_pos: VxVec2, absolute_pos: VxVec2, mouse_button: VxMouseButton, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			local_pos,
			absolute_pos,
			mouse_button,
			key_modifiers,
		}
	}

	#[inline]
	pub fn local_pos(&self) -> VxVec2 { self.local_pos }
	#[inline]
	pub fn absolute_pos(&self) -> VxVec2 { self.absolute_pos }
	#[inline]
	pub fn mouse_button(&self) -> VxMouseButton { self.mouse_button }
	#[inline]
	pub fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }

	#[inline]
	pub(crate) fn update_local_pos(&mut self, pos: VxVec2) { self.local_pos = pos; }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VxWidgetMouseWheelEvent {
	local_pos: VxVec2,
	absolute_pos: VxVec2,
	wheel_delta: VxMouseWheelDelta,
	key_modifiers: VxKeyModifiers,
}
impl VxWidgetMouseWheelEvent {
	#[inline]
	pub fn new(local_pos: VxVec2, absolute_pos: VxVec2, wheel_delta: VxMouseWheelDelta, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			local_pos,
			absolute_pos,
			wheel_delta,
			key_modifiers
		}
	}
	
	#[inline]
	pub const fn local_pos(&self) -> VxVec2 { self.local_pos }
	#[inline]
	pub const fn absolute_pos(&self) -> VxVec2 { self.absolute_pos }
	#[inline]
	pub const fn wheel_delta(&self) -> VxMouseWheelDelta { self.wheel_delta }
	#[inline]
	pub const fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }

	#[inline]
	pub(crate) fn update_local_pos(&mut self, pos: VxVec2) { self.local_pos = pos; }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VxWidgetKeyEvent {
	key: VxKey,
	location: VxKeyLocation,
	is_pressed: bool,
	is_repeat: bool,
	modifiers: VxKeyModifiers,
}
impl VxWidgetKeyEvent {
	pub fn new(key: VxKey, location: VxKeyLocation, is_pressed: bool, is_repeat: bool, modifiers: VxKeyModifiers) -> Self {
		Self {
			key,
			location,
			is_pressed,
			is_repeat,
			modifiers,
		}
	}

	#[inline]
	pub const fn key(self) -> VxKey { self.key }
	#[inline]
	pub const fn location(self) -> VxKeyLocation { self.location }
	#[inline]
	pub const fn is_pressed(self) -> bool { self.is_pressed }
	#[inline]
	pub const fn is_repeat(self) -> bool { self.is_repeat }
	#[inline]
	pub const fn modifiers(self) -> VxKeyModifiers { self.modifiers }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VxWindowEvent {
	MousePressEvent { event: VxWindowMouseEvent },
	MouseReleaseEvent { event: VxWindowMouseEvent },
	MouseMoveEvent { event: VxWindowMouseEvent },
	MouseEnterEvent,
	MouseLeaveEvent,
	MouseWheelEvent { event: VxWindowMouseWheelEvent },
	KeyPressEvent { event: VxWindowKeyEvent },
	KeyReleaseEvent { event: VxWindowKeyEvent },

	WindowResizedEvent { new_size: VxSize, },
	ThemeChangedEvent { new_theme: VxThemeMode },
	WindowScaleFactorChanged { new_scale_factor: f32 },
}

pub enum VxWindowRequest {
	ShowNewWindow { builder: Box<dyn VxWindowBuilder> },
	CloseWindow { target_window_id: WinitWindowId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VxEventResult {
	/// 処理を終了
	Accept,
	/// 処理を無視
	Ignore,
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VxWindowMouseEvent {
	occurs_pos: VxVec2,
	mouse_button: VxMouseButton,
	key_modifiers: VxKeyModifiers,
}
impl VxWindowMouseEvent {
	#[inline]
	pub(crate) fn new(occurs_pos: VxVec2, mouse_button: VxMouseButton, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			occurs_pos,
			mouse_button,
			key_modifiers
		}
	}
	#[inline]
	pub const fn pos(&self) -> VxVec2 { self.occurs_pos }
	#[inline]
	pub const fn mouse_button(&self) -> VxMouseButton { self.mouse_button }
	#[inline]
	pub const fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }
}


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VxWindowMouseWheelEvent {
	occurs_pos: VxVec2,
	wheel_delta: VxMouseWheelDelta,
	phase: VxInputEventPhase,
	key_modifiers: VxKeyModifiers,
}

impl VxWindowMouseWheelEvent {
	#[inline]
	pub(crate) fn new(occurs_pos: VxVec2, wheel_delta: VxMouseWheelDelta, phase: VxInputEventPhase, key_modifiers: VxKeyModifiers) -> Self {
		Self {
			occurs_pos,
			wheel_delta,
			phase,
			key_modifiers
		}
	}
	#[inline]
	pub const fn pos(&self) -> VxVec2 { self.occurs_pos }
	#[inline]
	pub const fn wheel_delta(&self) -> VxMouseWheelDelta { self.wheel_delta }
	#[inline]
	pub const fn phase(&self) -> VxInputEventPhase { self.phase }
	#[inline]
	pub const fn key_modifiers(&self) -> VxKeyModifiers { self.key_modifiers }
}


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VxWindowKeyEvent {
	key: VxKey,
	location: VxKeyLocation,
	repeat: bool,
	modifiers: VxKeyModifiers,
}

impl VxWindowKeyEvent {
	#[inline]
	pub(crate) fn new(key: VxKey, location: VxKeyLocation, repeat: bool, modifiers: VxKeyModifiers) -> Self {
		Self {
			key,
			location,
			repeat,
			modifiers,
		}
	}
	#[inline]
	pub const fn key(&self) -> VxKey { self.key }
	#[inline]
	pub const fn location(&self) -> VxKeyLocation { self.location }
	#[inline]
	pub const fn is_repeat(&self) -> bool { self.repeat }
	#[inline]
	pub const fn key_modifiers(&self) -> VxKeyModifiers { self.modifiers }
}