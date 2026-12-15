use std::cell::RefCell;
use std::ptr::null;
use std::sync::OnceLock;
use glfw::{Context, Glfw, GlfwReceiver, PWindow, WindowEvent};
use crate::shader_manager::ShaderManager;
use crate::object_manager::ObjectManager;

pub static mut ENGINE_INSTANCE: *mut MochinekoEngine = std::ptr::null_mut();

pub struct MochinekoEngine {
    shader_manager: ShaderManager,
    window: Option<PWindow>,
    glfw: Option<Glfw>,
    events: Option<GlfwReceiver<(f64, WindowEvent)>>,
    obj_manager: ObjectManager
}

impl MochinekoEngine {

    pub fn new() -> Self {
        return Self {
            shader_manager: ShaderManager::new(),
            window: None,
            glfw: None,
            events: None,
            obj_manager: ObjectManager::new()
        }
    }

    pub unsafe fn init(&mut self) -> bool {
        Self::init_gl(self);
        self.shader_manager.init_manager();
        self.obj_manager.init_manager();
        return true;
    }

    pub fn init_gl(&mut self) -> bool {
        self.glfw = Some(glfw::init(glfw::fail_on_errors)
                             .expect("GLFWの初期化に失敗しました"));
        let (window, events) =
            self.glfw.as_mut().unwrap().create_window(
                1280,
                720,
                "Game",
                glfw::WindowMode::Windowed).unwrap();
        self.window = Some(window);
        self.events = Some(events);

        if let Some(window) = self.window.as_mut() {
            window.make_current();
            window.set_key_polling(true);

            gl::load_with(|s| {
                window.get_proc_address(s)
                    .map_or(null(), |p| p as *const _)
            });
        }
        return true;
    }

    pub fn get(&mut self) -> (&mut PWindow, &mut GlfwReceiver<(f64, WindowEvent)>, &mut ShaderManager, &mut Glfw, &mut ObjectManager) {
        return  (
            self.window.as_mut().unwrap(),
            self.events.as_mut().unwrap(),
            &mut self.shader_manager,
            self.glfw.as_mut().unwrap(),
            &mut self.obj_manager
        )
    }

    pub fn get_window(&mut self) -> Option<&mut PWindow> {
        return self.window.as_mut();
    }

    pub fn get_events(&mut self) -> Option<&mut GlfwReceiver<(f64, WindowEvent)>> {
        return self.events.as_mut();
    }

    pub fn get_shader_manager(&mut self) -> &mut ShaderManager {
        return &mut self.shader_manager;
    }

    pub fn get_glfw(&mut self) -> Option<&mut Glfw> {
        return self.glfw.as_mut();
    }
}