# Show MD

## Purpose
A purpose of the project to show .md file as HTML/CSS in a  browser

## Install
Copy the built CGI script to CGI directory of [Sim HTTP](https://github.com/vernisaz/simhttp) or other CGI enabled server.

## Build
You need to have [RustBee](https://github.com/vernisaz/rust_bee) installed and then
cloned the following repositories 

- [SimpleWeb](https://github.com/vernisaz/simweb) 
- [Markdown]( https://github.com/wooorm/markdown-rs)
- [Scripts](https://github.com/vernisaz/simscript)

The rest is a quite simple:
- build *simweb* running `rb` in its repository
- build *markdown* running `rb` in its repository (dependency crates build can be required)
- build the CGI running `rb` here
 
access it using 
http://myserver:3000/rustcgi/showmd?src=/home/vernisaz/projects/simhttp/README.md

If you prefer using Cargo, then you need to create .toml manifest first.

## Supplements 
### markdown build script
``` 7b
# from https://github.com/wooorm/markdown-rs
# the repository location - workspace/side/markdown-rs
crate  =markdown
crate main=lib
crate_src=src
dep_crates=[--extern,unicode_id]
comp opts=[-C,opt-level=3]
test file=tests/test_gen
#all paths are relative assuming that the crate resides in workspace/side/markdown-rs
common =..${~/~}..${~/~}simscript${~/~}comm-crate.7b:file
common_test =..${~/~}..${~/~}simscript${~/~}comm-test.7b:file
crate_dir=..${~/~}..${~/~}crates 

include(common);

include(common_test)
```
### markdown patch
``` diff
diff --git a/src/message.rs b/src/message.rs
index 5b288dd..a6f9b6d 100644
--- a/src/message.rs
+++ b/src/message.rs
@@ -1,5 +1,6 @@
 use crate::unist::{Point, Position};
 use alloc::{boxed::Box, fmt, string::String};
+use core::error::Error;
 
 #[derive(Clone, Debug, PartialEq)]
 pub struct Message {
@@ -23,6 +24,10 @@ impl fmt::Display for Message {
     }
 }
 
+impl Error for Message {
+    // Optional: fn source(&self) -> Option<&(Error + 'static)> { None }
+}
+
 /// Somewhere.
 #[derive(Clone, Debug, PartialEq)]
 pub enum Place {
```
