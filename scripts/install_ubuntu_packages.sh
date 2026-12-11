#!/bin/bash

set -euo pipefail

cd "$(dirname "$0")"

sudo apt-get update

# Install dependencies of the cpp-driver even if they are already on CI so that we can run this locally.
# libuv1-dev pulls in the matching runtime package (named libuv1t64 on Ubuntu 24.04 and later).
sudo apt-get install -y libuv1-dev cmake g++ libssl-dev zlib1g-dev

# Set VERSION to one of the tags here: https://github.com/apache/cassandra-cpp-driver/tags
# This is the version of the cpp driver that will be installed and therefore tested against.
# COMMIT is the commit that tag points at, checked so that a moved tag is noticed.
VERSION=2.17.2
COMMIT=20fda8b3c73b88bb049024cb4d05834efad71b44

PACKAGE_NAME="cassandra-cpp-driver_${VERSION}-1_amd64"
FILE_PATH="packages/${PACKAGE_NAME}.deb"

# Create package if it doesnt already exist
if [ ! -f "$FILE_PATH" ]; then
    rm -rf cpp-driver # Clean just in case the script failed halfway through last time
    git clone --depth 1 --branch "$VERSION" https://github.com/apache/cassandra-cpp-driver cpp-driver
    pushd cpp-driver

    if [ "$(git rev-parse HEAD)" != "$COMMIT" ]; then
        echo "Tag $VERSION is at $(git rev-parse HEAD), expected $COMMIT" >&2
        exit 1
    fi

    # CMAKE_POLICY_VERSION_MINIMUM lets CMake 4 configure the driver's old
    # cmake_minimum_required(); older CMake ignores it.
    cmake -DCMAKE_INSTALL_PREFIX:PATH=/usr -DCMAKE_INSTALL_LIBDIR:PATH=/usr/lib \
        -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -Wno-error .
    make -j"$(nproc)"

    mkdir -p "$PACKAGE_NAME/DEBIAN"
    make DESTDIR="$PACKAGE_NAME/" install

    cp ../cassandra-cpp-driver.control "$PACKAGE_NAME/DEBIAN/control"
    sed -i "s/VERSION/${VERSION}/g" "$PACKAGE_NAME/DEBIAN/control"
    dpkg-deb --build "$PACKAGE_NAME"

    mkdir -p ../packages
    cp "${PACKAGE_NAME}.deb" "../$FILE_PATH"

    popd
    rm -rf cpp-driver
fi

sudo dpkg -i "$FILE_PATH"
sudo ldconfig
