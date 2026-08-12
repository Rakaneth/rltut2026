OUTPUT=onc.zip
cargo clean
./web.sh -z $OUTPUT
butler push target/$OUTPUT Rakaneth/rl-tutorial-2026-orcs-n-goblins:web