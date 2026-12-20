/********************************************************************************
 * Copyright (c) 2026 Contributors to the Eclipse Foundation
 *
 * See the NOTICE file(s) distributed with this work for additional
 * information regarding copyright ownership.
 *
 * This program and the accompanying materials are made available under the
 * terms of the Apache License Version 2.0 which is available at
 * https://www.apache.org/licenses/LICENSE-2.0
 *
 * SPDX-License-Identifier: Apache-2.0
 ********************************************************************************/

use pyo3::prelude::*;
use up_rust::UAttributes as RustUAttributes;
use up_rust::UMessageType as RustUMessageType;
use up_rust::UPayloadFormat as RustUPayloadFormat;
use up_rust::UPriority as RustUPriority;

use crate::local_transport::UUri;
use crate::ucode::UCode;
use crate::uuid::UUID;

/// UAttributes class
#[pyclass(from_py_object)]
#[derive(Clone)]
pub struct UAttributes {
    pub(crate) inner: RustUAttributes,
}

#[pymethods]
impl UAttributes {
    fn get_id(&self) -> Option<UUID> {
        self.inner.id.as_ref().map(|rust_uuid| UUID {
            inner: rust_uuid.clone(),
        })
    }

    fn get_type_(&self) -> Option<UMessageType> {
        self.inner.type_.enum_value().ok().map(Into::into)
    }

    fn get_source(&self) -> Option<UUri> {
        self.inner.source.as_ref().map(|rust_source| UUri {
            inner: rust_source.clone(),
        })
    }

    fn get_sink(&self) -> Option<UUri> {
        self.inner.sink.as_ref().map(|rust_sink| UUri {
            inner: rust_sink.clone(),
        })
    }

    fn get_priority(&self) -> Option<UPriority> {
        self.inner.priority.enum_value().ok().map(Into::into)
    }

    fn get_ttl(&self) -> Option<u32> {
        self.inner.ttl
    }

    fn get_permission_level(&self) -> Option<u32> {
        self.inner.permission_level
    }

    fn get_commstatus(&self) -> Option<UCode> {
        self.inner
            .commstatus
            .and_then(|c| c.enum_value().ok())
            .map(|rust_commstatus| UCode {
                _inner: rust_commstatus,
            })
    }

    fn get_reqid(&self) -> Option<UUID> {
        self.inner.reqid.as_ref().map(|rust_reqid| UUID {
            inner: rust_reqid.clone(),
        })
    }

    fn get_token(&self) -> Option<String> {
        self.inner.token.clone()
    }

    fn get_traceparent(&self) -> Option<String> {
        self.inner.traceparent.clone()
    }

    fn get_payload_format(&self) -> Option<UPayloadFormat> {
        self.inner.payload_format.enum_value().ok().map(Into::into)
    }
}

#[pyclass(from_py_object, eq, eq_int, name = "UMessageType")]
#[derive(Clone, Copy, PartialEq)]
pub enum UMessageType {
    UNSPECIFIED = 0,
    PUBLISH = 1,
    REQUEST = 2,
    RESPONSE = 3,
    NOTIFICATION = 4,
}
impl From<RustUMessageType> for UMessageType {
    fn from(t: RustUMessageType) -> Self {
        match t {
            RustUMessageType::UMESSAGE_TYPE_UNSPECIFIED => Self::UNSPECIFIED,
            RustUMessageType::UMESSAGE_TYPE_PUBLISH => Self::PUBLISH,
            RustUMessageType::UMESSAGE_TYPE_REQUEST => Self::REQUEST,
            RustUMessageType::UMESSAGE_TYPE_RESPONSE => Self::RESPONSE,
            RustUMessageType::UMESSAGE_TYPE_NOTIFICATION => Self::NOTIFICATION,
        }
    }
}

impl From<RustUPayloadFormat> for UPayloadFormat {
    fn from(f: RustUPayloadFormat) -> Self {
        match f {
            RustUPayloadFormat::UPAYLOAD_FORMAT_UNSPECIFIED => Self::UNSPECIFIED,
            RustUPayloadFormat::UPAYLOAD_FORMAT_PROTOBUF_WRAPPED_IN_ANY => {
                Self::PROTOBUF_WRAPPED_IN_ANY
            }
            RustUPayloadFormat::UPAYLOAD_FORMAT_PROTOBUF => Self::PROTOBUF,
            RustUPayloadFormat::UPAYLOAD_FORMAT_JSON => Self::JSON,
            RustUPayloadFormat::UPAYLOAD_FORMAT_SOMEIP => Self::SOMEIP,
            RustUPayloadFormat::UPAYLOAD_FORMAT_SOMEIP_TLV => Self::SOMEIP_TLV,
            RustUPayloadFormat::UPAYLOAD_FORMAT_RAW => Self::RAW,
            RustUPayloadFormat::UPAYLOAD_FORMAT_TEXT => Self::TEXT,
            RustUPayloadFormat::UPAYLOAD_FORMAT_SHM => Self::SHM,
        }
    }
}

#[pyclass(from_py_object, eq, eq_int, name = "UPriority")]
#[derive(Clone, Copy, PartialEq)]
pub enum UPriority {
    UNSPECIFIED = 0,
    CS0 = 1,
    CS1 = 2,
    CS2 = 3,
    CS3 = 4,
    CS4 = 5,
    CS5 = 6,
    CS6 = 7,
}

impl From<RustUPriority> for UPriority {
    fn from(p: RustUPriority) -> Self {
        match p {
            RustUPriority::UPRIORITY_UNSPECIFIED => Self::UNSPECIFIED,
            RustUPriority::UPRIORITY_CS0 => Self::CS0,
            RustUPriority::UPRIORITY_CS1 => Self::CS1,
            RustUPriority::UPRIORITY_CS2 => Self::CS2,
            RustUPriority::UPRIORITY_CS3 => Self::CS3,
            RustUPriority::UPRIORITY_CS4 => Self::CS4,
            RustUPriority::UPRIORITY_CS5 => Self::CS5,
            RustUPriority::UPRIORITY_CS6 => Self::CS6,
        }
    }
}

impl From<UPriority> for RustUPriority {
    fn from(p: UPriority) -> Self {
        match p {
            UPriority::UNSPECIFIED => Self::UPRIORITY_UNSPECIFIED,
            UPriority::CS0 => Self::UPRIORITY_CS0,
            UPriority::CS1 => Self::UPRIORITY_CS1,
            UPriority::CS2 => Self::UPRIORITY_CS2,
            UPriority::CS3 => Self::UPRIORITY_CS3,
            UPriority::CS4 => Self::UPRIORITY_CS4,
            UPriority::CS5 => Self::UPRIORITY_CS5,
            UPriority::CS6 => Self::UPRIORITY_CS6,
        }
    }
}

#[pyclass(from_py_object, eq, eq_int, name = "UPayloadFormat")]
#[derive(Clone, Copy, PartialEq)]
#[allow(non_camel_case_types)]
pub enum UPayloadFormat {
    UNSPECIFIED = 0,
    PROTOBUF_WRAPPED_IN_ANY = 1,
    PROTOBUF = 2,
    JSON = 3,
    SOMEIP = 4,
    SOMEIP_TLV = 5,
    RAW = 6,
    TEXT = 7,
    SHM = 8,
}
