use tsync::tsync;

#[tsync]
struct Author {
    name: String,
}

struct InternalNote {
    text: String,
}
