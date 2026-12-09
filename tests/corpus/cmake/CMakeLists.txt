# A sample that tries the corners of CMake.
cmake_minimum_required(VERSION 3.20)
project(Sample VERSION 1.2.3 LANGUAGES C CXX)

#[[ A bracket
comment ]]
#[==[ Another one with ]] inside ]==]

set(SOURCES main.c util.c)
set(QUOTED "a string with ${SOURCES} and \"escapes\" and $ENV{HOME}")
set(BRACKET [=[a [[bracket]] argument]=])
option(WITH_TESTS "Build the tests" ON)

if(WITH_TESTS AND NOT CMAKE_CROSSCOMPILING)
    enable_testing()
    add_subdirectory(tests)
elseif(DEFINED ENV{CI})
    message(STATUS "CI: $ENV{CI}")
endif()

add_library(sample STATIC ${SOURCES})
target_include_directories(sample PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>)
target_compile_options(sample PRIVATE -Wall -Wextra)

foreach(src IN LISTS SOURCES)
    get_filename_component(name ${src} NAME_WE)
endforeach()

function(helper arg)
    set(${arg} "value" PARENT_SCOPE)
endfunction()
