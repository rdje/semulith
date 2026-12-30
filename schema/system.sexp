;; system.sexp — the schema for one whole software system that runs on a modelled board (systems/<id>/system.sexp).
;;
;; Every byte that reaches the board's memory comes from here: each download is named by address, size and SHA-256, and so is the file taken out of it;
;; the authored files beside the document (the board's description for the kernel, the first program, and what is typed on the serial port) are named by path. `scripts/linux_system.py`
;; fetches, builds and runs it, and refuses a byte that differs. What a run must show is stated here too, before it runs (P6-LINUX.1).
;; A system with a disk (P7-COMPUTER.2) is switched on once for each `expect`, in their order, and finds the disk as the time before left it.

(schema (id "system"))

(construct (name system)
  (field (name id) (type string) (min-length 1))
  (field (name board) (type string) (min-length 1))
  (field (name purpose) (type string) (min-length 1))
  (field (name download) (type form) (head download) (repeat yes))
  (field (name device_tree) (type string) (min-length 1))
  (field (name first_program) (type string) (min-length 1))
  (field (name session) (type string) (optional yes) (min-length 1))
  (field (name boot_arguments) (type string) (min-length 1))
  (field (name place) (type form) (head place))
  (field (name first_stage) (type form) (head first_stage) (optional yes))
  (field (name disk) (type form) (head disk) (optional yes))
  (field (name work) (type form) (head work) (repeat yes) (optional yes))
  (field (name network) (type form) (head network) (optional yes))
  (field (name image_sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name expect) (type form) (head expect) (repeat yes)))

;; `role package`: a package of the distribution, put on the disk whole; a system has as many as it needs. `member`: the file taken out of the archive; `packing gzip`: that file is itself compressed. A download that is used whole names no member.
(construct (name download)
  (field (name role) (type symbol) (values firmware) (values kernel) (values root) (values disk-tools) (values package))
  (field (name title) (type string) (min-length 1))
  (field (name licence) (type string) (min-length 1))
  (field (name url) (type string) (min-length 1))
  (field (name byte_size) (type integer))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z"))
  (field (name member) (type string) (optional yes) (min-length 1))
  (field (name packing) (type symbol) (values gzip) (optional yes))
  (field (name content_sha256) (type string) (optional yes) (pattern "^[0-9a-f]{64}\\Z")))

;; What the RAM disk holds when the distribution itself is on the disk: `file`, a file of the `root` download, and `driver`, a module of the kernel package by its path without the ending.
;; A driver goes to /modules with all that it needs, and /modules/order names them in the order to load.
(construct (name first_stage)
  (field (name file) (type string) (repeat yes) (pattern "^[A-Za-z0-9._-]+(/[A-Za-z0-9._-]+)*\\Z"))
  (field (name driver) (type string) (repeat yes) (pattern "^[a-z0-9_-]+(/[a-z0-9_-]+)+\\Z")))

;; An ext4 file system over the whole disk, with the files of the `root` download, the authored files of `add`, and /sums, the SHA-256 of each file as the host computed it. `time`, in seconds
;; since 1970, is that of every file, and `uuid` names the file system and seeds its hashes, so the bytes are the same each time. `left` and `gone` say what the host must find after the last run:
;; a file of `times` equal lines, so its bytes come from this rule and from no run, and a path that is no longer there. `run`: the run that writes it.
;; `archive`: where the disk holds the archive that scripts/linux_work.py makes.
(construct (name disk)
  (field (name mebibytes) (type integer))
  (field (name uuid) (type string) (pattern "^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}\\Z"))
  (field (name time) (type integer))
  (field (name add) (type form) (head add) (repeat yes))
  (field (name archive) (type string) (optional yes) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name left) (type form) (head left) (repeat yes) (optional yes))
  (field (name gone) (type string) (repeat yes) (optional yes) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name image_sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

(construct (name add)
  (field (name file) (type string) (min-length 1))
  (field (name path) (type string) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name mode) (type symbol) (values file) (values program)))

(construct (name left)
  (field (name path) (type string) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name line) (type string) (min-length 1))
  (field (name times) (type integer))
  (field (name run) (type integer)))

;; What the machine has to work out, and this host works out too, with its own tools (P7-COMPUTER.3; scripts/linux_work.py). `file` is a script or a C program beside the document, which the disk
;; has as well. Between `=== ID ===` and `=== ID ended with N ===` the console of the run `run` must have the lines that the host prints, and N is the host's exit status. `output_sha256` is the hash
;; of those lines, written down before any run. `leaves`: a file that the work leaves on the disk and the host reads there.
;; `kind database`: the power fails during the run `run`, and the next one goes on. What each must print follows from the rows' rule by arithmetic, and `output_sha256` is that of a run without a cut.
(construct (name work)
  (field (name id) (type string) (pattern "^W-[A-Z0-9]+(-[A-Z0-9]+)*\\Z"))
  (field (name kind) (type symbol) (values script) (values program) (values database))
  (field (name file) (type string) (min-length 1))
  (field (name run) (type integer))
  (field (name leaves) (type string) (optional yes) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name output_sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

;; The other machine on the network (P7-COMPUTER.4; scripts/linux_network.py): `address` is its own, and `machine` the one that it gives to this system. `gives`: a file that the system fetches from
;; it and stores at `path`, where the host reads it after the last run. `asks`: a file of the disk, at `path`, that the other machine asks for by `name`, all of them at once. `missing`: a name that it
;; asks for too, and no file has it. The files follow from their names and numbers of lines by the script's rule, so each `sha256` was known before any run. `loses`: the one packet of this file that
;; the other machine loses on purpose, in its middle or its last. Each run is recorded, and the recording gives the same run again (`--network-replay`).
(construct (name network)
  (field (name address) (type string) (pattern "^[0-9]{1,3}(\\.[0-9]{1,3}){3}\\Z"))
  (field (name machine) (type string) (pattern "^[0-9]{1,3}(\\.[0-9]{1,3}){3}\\Z"))
  (field (name gives) (type form) (head gives) (repeat yes))
  (field (name asks) (type form) (head asks) (repeat yes))
  (field (name missing) (type string) (pattern "^[a-z0-9]+\\Z")))

(construct (name gives)
  (field (name name) (type string) (pattern "^[a-z0-9]+\\Z"))
  (field (name path) (type string) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name lines) (type integer))
  (field (name loses) (type symbol) (values middle) (values last) (optional yes))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

(construct (name asks)
  (field (name name) (type string) (pattern "^[a-z0-9]+\\Z"))
  (field (name path) (type string) (pattern "^(/[A-Za-z0-9._-]+)+\\Z"))
  (field (name lines) (type integer))
  (field (name loses) (type symbol) (values middle) (values last) (optional yes))
  (field (name sha256) (type string) (pattern "^[0-9a-f]{64}\\Z")))

;; Where each part goes in memory: the kernel at the address its own header asks for, the rest above it.
(construct (name place)
  (field (name kernel) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name root) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name start) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z"))
  (field (name device_tree) (type string) (pattern "^0x[0-9a-f]{1,4}(_[0-9a-f]{4})*\\Z")))

;; `line`: text the console must show, each at least once and in this order. `never`: text it must not show. `shared_least`: how often, at least, the timer must take the processor
;; from a program so that another goes on. The board's command counts that on the processor itself. `disk_access read-only`: this time the machine has a disk that nothing can write.
;; `cold same`: afterwards each of the starts is made again on its own, from power-on, with the disk as the start before left it. One after another, they have to print what this run printed, and to
;; exchange the same packets at the same ticks. So a restart leaves nothing of the life before but the disk (P7-COMPUTER.5).
;; `power cut`: the power fails at `step_bound`, whatever the machine is doing, and the disk keeps what was flushed.
(construct (name expect)
  (field (name line) (type string) (repeat yes) (min-length 1))
  (field (name never) (type string) (repeat yes) (min-length 1))
  (field (name exit_status) (type integer))
  (field (name restarts) (type integer) (optional yes))
  (field (name shared_least) (type integer) (optional yes))
  (field (name disk_access) (type symbol) (values read-only) (optional yes))
  (field (name cold) (type symbol) (values same) (optional yes))
  (field (name power) (type symbol) (values cut) (optional yes))
  (field (name step_bound) (type integer)))
