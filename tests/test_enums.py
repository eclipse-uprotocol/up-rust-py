"""
SPDX-FileCopyrightText: 2026 Contributors to the Eclipse Foundation

See the NOTICE file(s) distributed with this work for additional
information regarding copyright ownership.

This program and the accompanying materials are made available under the
terms of the Apache License Version 2.0 which is available at

    http://www.apache.org/licenses/LICENSE-2.0

SPDX-License-Identifier: Apache-2.0
"""

from up_rust_py import UMessageType, UPayloadFormat, UPriority


def test_enum_values():
    assert int(UPriority.CS4) == 5
    assert int(UPayloadFormat.TEXT) == 7
    assert UMessageType.PUBLISH != UMessageType.NOTIFICATION
