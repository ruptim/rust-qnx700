set trace-commands on
set auto-load python-scripts on
target qnx 192.168.220.128:8000
#target qnx 192.168.56.101:8000
upload target/x86_64-pc-nto-qnx700/debug/qnx_mvp_std /tmp/qnx_mvp_std
file target/x86_64-pc-nto-qnx700/debug/qnx_mvp_std

