use std::ffi::CString;
use gl::types::{GLchar, GLuint};
use glfw::ffi::GLFW_FALSE;
use nalgebra_glm as glm;
use nalgebra_glm::Number;
use crate::mochineko_engine::ENGINE_INSTANCE;

pub struct Triangle {
    name: String,
    dead: bool,
    vertices: [f32; 9],
    vao: GLuint,
    vbo: GLuint,
    location: glm::Vec3,
    rotation: glm::Vec3,
    scale: glm::Vec3
}

impl Triangle {

    pub fn new() -> Self {
        return Self {
            name: "Triangle".to_string(),
            dead: false,
            vertices: [
                0.0,  100.0, 0.0,
                0.0, 0.0, 0.0,
                100.0, 0.0, 0.0,
            ],
            vao: 0,
            vbo: 0,
            location: glm::vec3(0.0, 0.0, 0.0),
            rotation: glm::vec3(0.0, 0.0, 0.0),
            scale: glm::vec3(1.0, 1.0, 1.0)
        }
    }

    pub fn init(&mut self) -> bool {
        unsafe {
            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);
            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (self.vertices.len() * size_of::<f32>()) as isize,
                self.vertices.as_ptr() as *const _,
                gl::STATIC_DRAW);
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                (3 * size_of::<f32>()) as i32,
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);
        }

        return true;
    }

    pub fn update(&mut self) {
        let mut proj_mat = glm::ortho(0.0, 1280.0, 720.0, 0.0, 100.0, -100.0);
        let mut view_mat = glm::Mat4::identity();
        let mut world_mat = glm::Mat4::identity();
        world_mat = glm::translate(&world_mat, &self.location);
        world_mat = glm::scale(&world_mat, &self.scale);
        // let mut projViewWorldMat = proj_mat * view_mat * world_mat;

        unsafe {
            let mut engine = ENGINE_INSTANCE.as_mut().unwrap();
            let mut shaderManager = engine.get_shader_manager();
            let mut shaderProgram = shaderManager.get_shader_program();

            gl::UseProgram(shaderManager.get_shader_program());
            let mut uniform_world_mat = gl::GetUniformLocation(shaderProgram, CString::new("uWorldMatrix").unwrap().as_ptr());
            gl::UniformMatrix4fv(uniform_world_mat, 1, gl::FALSE, glm::value_ptr(&world_mat).as_ptr());
            let mut uniform_view_mat = gl::GetUniformLocation(shaderProgram, CString::new("uViewMatrix").unwrap().as_ptr());
            gl::UniformMatrix4fv(uniform_view_mat, 1, gl::FALSE, glm::value_ptr(&view_mat).as_ptr());
            let mut uniform_proj_mat = gl::GetUniformLocation(shaderProgram, CString::new("uProjectionMatrix").unwrap().as_ptr());
            gl::UniformMatrix4fv(uniform_proj_mat, 1, gl::FALSE, glm::value_ptr(&proj_mat).as_ptr());
        }
    }

    pub fn draw(&mut self) {
        unsafe {
            gl::BindVertexArray(self.vao);
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
        }
    }

    pub fn release(&mut self) {

    }

    pub fn get_name(&mut self) -> &mut str {
        return self.name.as_mut();
    }

    pub fn is_dead(&mut self) -> bool {
        return self.dead;
    }
}