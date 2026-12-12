use std::ffi::CString;
use gl::types::{GLchar, GLenum, GLuint};
use glfw::Glfw;

pub struct ShaderManager {
    shader_program: GLuint
}

impl ShaderManager {

    pub fn new() -> Self {
        return Self {
            shader_program: 0 as GLuint
        }
    }

    pub unsafe fn init_manager(&mut self) -> bool {
        self.shader_program = gl::CreateProgram();
        self.load_file(gl::VERTEX_SHADER, "Vertex.glsl".parse().unwrap());
        self.load_file(gl::FRAGMENT_SHADER, "Fragment.glsl".parse().unwrap());
        return true;
    }

    pub fn load_file(&mut self, shader_type: GLenum, path: String) -> bool {
        let shader = match std::fs::read_to_string(path) {
            Ok(source) => source,
            Err(e) => {
                eprintln!("シェーダーファイル読み込み失敗: {}", e);
                return false;
            }
        };
        return Self::load_code(self, shader_type, &CString::new(shader).unwrap().as_ptr());
    }

    pub fn load_code(&mut self, shader_type: GLenum, code: *const *const GLchar) -> bool {
        unsafe {
            let shader = gl::CreateShader(shader_type);
            gl::ShaderSource(
                shader, 1, code, std::ptr::null()
            );
            gl::CompileShader(shader);
            gl::AttachShader(self.shader_program, shader);
            gl::LinkProgram(self.shader_program);
            gl::DeleteShader(shader);
        }

        return true;
    }

    pub fn get_shader_program(&mut self) -> GLuint {
        return self.shader_program;
    }
}