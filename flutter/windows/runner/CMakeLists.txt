cmake_minimum_required(VERSION 3.14)
project(runner LANGUAGES CXX)

# Define the application target. To change its name, change BINARY_NAME in the
# top-level CMakeLists.txt, not the value here, or `flutter run` will no longer
# work.
#
# Any new source files that you add to the application should be added here.
add_executable(${BINARY_NAME} WIN32
  "flutter_window.cpp"
  "main.cpp"
  "utils.cpp"
  "win32_desktop.cpp"
  "win32_window.cpp"
  "${FLUTTER_MANAGED_DIR}/generated_plugin_registrant.cc"
  "Runner.rc"
  "runner.exe.manifest"
)

# Apply the standard set of build settings. This can be removed for applications
# that need different build settings.
apply_standard_settings(${BINARY_NAME})

# Add preprocessor definitions for the build version.
# Versión propia de TuServerOnline (año.mes.día[.compilación]), no la de pubspec.yaml.
set(TSO_VERSION_FILE "${CMAKE_CURRENT_SOURCE_DIR}/../../../tso/version.txt")
file(STRINGS "${TSO_VERSION_FILE}" TSO_VERSION LIMIT_COUNT 1)
if(NOT TSO_VERSION MATCHES "^([0-9]+)\\.([0-9]+)\\.([0-9]+)(\\.([0-9]+))?$")
  message(FATAL_ERROR "tso/version.txt no es válido: ${TSO_VERSION}")
endif()
set(TSO_VERSION_BUILD 0)
if(CMAKE_MATCH_5)
  set(TSO_VERSION_BUILD ${CMAKE_MATCH_5})
endif()
target_compile_definitions(${BINARY_NAME} PRIVATE
  "FLUTTER_VERSION=\"${TSO_VERSION}\""
  "FLUTTER_VERSION_MAJOR=${CMAKE_MATCH_1}"
  "FLUTTER_VERSION_MINOR=${CMAKE_MATCH_2}"
  "FLUTTER_VERSION_PATCH=${CMAKE_MATCH_3}"
  "FLUTTER_VERSION_BUILD=${TSO_VERSION_BUILD}")

# Disable Windows macros that collide with C++ standard library functions.
target_compile_definitions(${BINARY_NAME} PRIVATE "NOMINMAX")

# Add dependency libraries and include directories. Add any application-specific
# dependencies here.
target_link_libraries(${BINARY_NAME} PRIVATE flutter flutter_wrapper_app)
target_include_directories(${BINARY_NAME} PRIVATE "${CMAKE_SOURCE_DIR}")

# Run the Flutter tool portions of the build. This must not be removed.
add_dependencies(${BINARY_NAME} flutter_assemble)
