import 'justfiles/linting.just'
import 'justfiles/docker.just'
import 'justfiles/hurl.just'

image_name := "ghcr.io/lunchtimecode/matata"
SERVER_PORT := "7070"


run *args:
    cargo run -- {{args}}


w:
    cargo watch --ignore 'assets/css' -s 'just run'
