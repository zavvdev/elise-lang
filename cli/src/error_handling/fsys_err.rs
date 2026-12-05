pub fn handle_fs_err(err: FSysErr) -> ! {
    msg_fsys::print_err(err);
    std::process::exit(1);
}
