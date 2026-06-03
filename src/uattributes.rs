use pyo3::prelude::*;
use up_rust::UAttributes as RustUAttributes;

/// UAttributes class
#[pyclass]
#[derive(Clone)]
pub struct UAttributes {
    pub(crate) inner: RustUAttributes,
}

#[pymethods]
impl UAttributes {
    // TODO(Sachin): implement python wrapper
    // #[getter]
    // fn get_id(&self) -> Option<UUID> {
    //     self.inner.id
    // }

    #[getter]
    fn get_ttl(&self) -> Option<u32> {
        self.inner.ttl
    }

    #[getter]
    fn get_permission_level(&self) -> Option<u32> {
        self.inner.permission_level
    }

    #[getter]
    fn get_token(&self) -> Option<String> {
        self.inner.token.clone()
    }

    #[getter]
    fn get_traceparent(&self) -> Option<String> {
        self.inner.traceparent.clone()
    }
}
