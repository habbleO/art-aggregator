## Todo:

### File Writing:
- Make writing a file check if a file with that name exists, and not overwrite it if it does. The
  new file should have [filename] (01).[extension] if there is already a file with the same name.
- Make writing a file go to images/[handle]/[filename]
- Make sure filenames remove bad characters like newlines and tabs.

### Docs and Testing:
- Add more documentation comments and inline comments.
- Add unit testing. (HIGH PRIORITY)
  - For network based functions, use a separate (sample) response to avoid tests failing offline.

### Features
- Add a FeedCrawler struct that automatically updates the cursor and can support making multiple
  requests.
- Add multithreading.
- Improve error handling and graceful shutdown.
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