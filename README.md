# Art Aggregator

Art Aggregator is a (work in progress) tool that downloads art from Bluesky accounts to your device.
It's intended for making backups of artists you enjoy so you can have that art offline.
It is Not intended as a third-party Bluesky client, or to replace using any social media. Please 
suport the artists you love!

## Todo:

### File Writing:
- Make writing a file go to images/[handle]/[filename]
- Make sure multiple images from one post appear adjacent and in order on disk.
- Currently, if the program is stopped after writing one image in a post, but not the other, then 
  upon rewrite, the first image will be written to again, before continuing on to the second one. 
  This isn't bad on its own, but it would be nice to also check if each individual image has been 
  written to. Each image should have a unique identifier, so that may (hopefully) be possible.

### Docs and Testing:
- Add more documentation comments and inline comments.
- Add unit testing. (HIGH PRIORITY)
  - For network based functions, use a separate (sample) response to avoid tests failing offline.

### Features
- Add a FeedCrawler struct that automatically updates the cursor and can support making multiple
  requests.
- Add multithreading.
- Improve error handling and graceful shutdown, including not completely failing on a recoverable 
  error.
- Add support for downloading images from reposts/in threads.
- Add support for only downloading images from the account itself, instead of reposts from other
  accounts.
- Add video support.
- Add support for other methods of downloading, such as linking a specific post.

### Distant features
- Add support for other websites (Tumblr, Twitter, etc.).
- Add locally hosted webpage to scroll through art like a normal social media.
- Add locally hosted database of currently downloaded images instead of using .json files.
- Make service more user-friendly. Add command line arguments and parsing (with clap maybe).