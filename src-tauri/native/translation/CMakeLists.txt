cmake_minimum_required(VERSION 3.24)
project(glagol_translation_worker LANGUAGES C CXX)

set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
set(CMAKE_POLICY_DEFAULT_CMP0091 NEW)
set(BUILD_SHARED_LIBS OFF CACHE BOOL "")
set(BUILD_CLI OFF CACHE BOOL "")
set(WITH_MKL OFF CACHE BOOL "")
set(WITH_RUY ON CACHE BOOL "")
set(OPENMP_RUNTIME NONE CACHE STRING "")
set(SPM_ENABLE_SHARED OFF CACHE BOOL "")
set(SPM_ENABLE_TCMALLOC OFF CACHE BOOL "")
set(SPM_ENABLE_MSVC_MT_BUILD ON CACHE BOOL "")
set(CMAKE_DISABLE_FIND_PACKAGE_OpenMP ON)

add_subdirectory("${CT2_SOURCE}" ct2 EXCLUDE_FROM_ALL)

# SentencePiece adds C++ switches through add_definitions(), which also sends
# them to the nested protobuf resource compiler under Ninja. The Windows
# version resource is self-contained and needs no command-line definitions.
set(CMAKE_RC_COMPILE_OBJECT "<CMAKE_RC_COMPILER> /fo <OBJECT> <SOURCE>")
add_subdirectory("${SPM_SOURCE}" spm EXCLUDE_FROM_ALL)

add_executable(glagol-translation-worker main.cpp)
target_compile_features(glagol-translation-worker PRIVATE cxx_std_20)
target_compile_options(glagol-translation-worker PRIVATE /utf-8)
# Only Windows system DLLs are imported. Keep DLL lookup out of the model folder.
target_link_options(glagol-translation-worker PRIVATE /DEPENDENTLOADFLAG:0x800)
target_link_libraries(glagol-translation-worker PRIVATE ctranslate2 sentencepiece-static absl::status)
