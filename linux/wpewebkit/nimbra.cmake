# WPE WebKit as Nimbra builds it: an initial CMake cache (`cmake -C nimbra.cmake`), read by
# scripts/wpe-build.sh (the .deb, the .rpm, the tarball and the AppImage) and by the Flatpak
# manifest (linux/com.riangle.nimbra.yml), so both build the same WebKit.
#
# The WPE port with the new WPE Platform API (wpe-webkit-2.0, wpe-platform-2.0), and only what
# a mail client shows: no audio or video (no GStreamer), no gamepads, no WebDriver, no
# legacy libwpe. Nimbra draws the pages itself through its own WPEDisplay, so of WPE's own
# platforms only the headless one is built (GBM and libdrm stay, for GPU buffers).
#
# Changing a line here changes the build's cache key in CI (.github/workflows/linux.yml):
# the next run builds WebKit again, which takes a few hours.

set(PORT "WPE" CACHE STRING "")
set(CMAKE_BUILD_TYPE "Release" CACHE STRING "")

# The WPE Platform API, headless only.
set(ENABLE_WPE_PLATFORM ON CACHE BOOL "")
set(ENABLE_WPE_PLATFORM_HEADLESS ON CACHE BOOL "")
set(ENABLE_WPE_PLATFORM_DRM OFF CACHE BOOL "")
set(ENABLE_WPE_PLATFORM_WAYLAND OFF CACHE BOOL "")
set(ENABLE_WPE_LEGACY_API OFF CACHE BOOL "")
set(ENABLE_WPE_QT_API OFF CACHE BOOL "")
set(ENABLE_WPE_1_1_API OFF CACHE BOOL "")
set(USE_GBM ON CACHE BOOL "")
set(USE_LIBDRM ON CACHE BOOL "")

# What the mail and the editor need: spell checking (Enchant, with the system's
# dictionaries), screen readers (ATK and AT-SPI), and AVIF, WOFF2 and color-managed images.
set(ENABLE_SPELLCHECK ON CACHE BOOL "")
set(USE_ATK ON CACHE BOOL "")
set(USE_AVIF ON CACHE BOOL "")
set(USE_WOFF2 ON CACHE BOOL "")
set(USE_LCMS ON CACHE BOOL "")

# No media: no GStreamer, audio, video, camera, WebRTC or codecs.
set(USE_GSTREAMER OFF CACHE BOOL "")
set(ENABLE_VIDEO OFF CACHE BOOL "")
set(ENABLE_WEB_AUDIO OFF CACHE BOOL "")
set(ENABLE_MEDIA_STREAM OFF CACHE BOOL "")
set(ENABLE_MEDIA_RECORDER OFF CACHE BOOL "")
set(ENABLE_WEB_RTC OFF CACHE BOOL "")
set(ENABLE_WEB_CODECS OFF CACHE BOOL "")
set(ENABLE_ENCRYPTED_MEDIA OFF CACHE BOOL "")
set(ENABLE_SPEECH_SYNTHESIS OFF CACHE BOOL "")
set(USE_FLITE OFF CACHE BOOL "")

# Nothing else a mail client uses.
set(ENABLE_GAMEPAD OFF CACHE BOOL "")
set(ENABLE_WEBDRIVER OFF CACHE BOOL "")
set(ENABLE_PDFJS OFF CACHE BOOL "")
set(ENABLE_XSLT OFF CACHE BOOL "")
set(ENABLE_MINIBROWSER OFF CACHE BOOL "")
set(ENABLE_COG OFF CACHE BOOL "")
set(ENABLE_DOCUMENTATION OFF CACHE BOOL "")
set(ENABLE_INTROSPECTION OFF CACHE BOOL "")
set(ENABLE_JOURNALD_LOG OFF CACHE BOOL "")
set(ENABLE_API_TESTS OFF CACHE BOOL "")
set(USE_JPEGXL OFF CACHE BOOL "")
set(USE_LIBHYPHEN OFF CACHE BOOL "")
set(USE_LIBBACKTRACE OFF CACHE BOOL "")
set(USE_SYSPROF_CAPTURE OFF CACHE BOOL "")
set(USE_SYSTEM_UNIFDEF OFF CACHE BOOL "")

# The web processes in bubblewrap, with the system's bwrap and xdg-dbus-proxy (the packages
# depend on them). The WPE 2.0 API always turns the sandbox on.
set(ENABLE_BUBBLEWRAP_SANDBOX ON CACHE BOOL "")
set(BWRAP_EXECUTABLE "/usr/bin/bwrap" CACHE FILEPATH "")
set(DBUS_PROXY_EXECUTABLE "/usr/bin/xdg-dbus-proxy" CACHE FILEPATH "")
