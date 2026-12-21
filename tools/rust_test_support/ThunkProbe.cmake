# Assemble only the shipping Win64 thunk. Run the MASM register probe without
# linking the game host or any renderer code, using the repository toolchain.
function(cvr_test_rust_thunk test_name source)
    find_program(CVR_RUSTC rustc REQUIRED)
    set(root "${CMAKE_CURRENT_FUNCTION_LIST_DIR}/../../rust")
    set(thunk "${root}/crates/cvr-render/src/asm_thunks/${source}.rs")
    set(obj "${CMAKE_CURRENT_BINARY_DIR}/${source}.obj")
    add_custom_command(OUTPUT "${obj}"
        COMMAND "${CVR_RUSTC}" --edition=2021 --crate-type=lib --emit=obj -o "${obj}" "${thunk}"
        WORKING_DIRECTORY "${root}"
        DEPENDS "${thunk}" VERBATIM)
    add_executable(${test_name}_rust abi.cpp abi_probe.asm "${obj}")
    target_compile_features(${test_name}_rust PRIVATE cxx_std_20)
    add_test(NAME ${test_name}_rust COMMAND ${test_name}_rust)
endfunction()
