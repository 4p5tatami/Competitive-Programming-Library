cmake_minimum_required(VERSION 3.20)
project(cp_library LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

file(GLOB SOURCES CONFIGURE_DEPENDS "*.cpp")

if(SOURCES)
    add_library(algorithms OBJECT ${SOURCES})
else()
    add_library(algorithms INTERFACE)
endif()
