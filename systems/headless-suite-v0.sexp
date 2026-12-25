;; headless-suite-v0.sexp — what the first useful headless computer has to do (schema/workload-suite.sexp; P7-COMPUTER.1), written before its devices exist.
;; `python3 scripts/workload_suite.py --check` holds it to its task tree. The gate `SYSTEM` (ROADMAP.md P7) will ask for a recorded run of every workload here, and for nothing else.

(suite (id "headless-suite-v0") (gate SYSTEM) (tree "P7-COMPUTER")
  (statement "A computer without a screen that keeps files, works on them, talks to another machine, restarts, and can be stopped in the middle and continued.")
  (rule "Every workload runs under an unmodified distribution kernel on a modelled board with an unmodified firmware.")
  (rule "A workload passes only if two runs from the same inputs give the same console and the same disk, to the byte.")
  (rule "An expected result is found without the model and written down before the run it judges. A result copied from the model counts for nothing.")
  (rule "What comes from outside, typed or sent, is a recording with its times. No run reads a live clock or a live network."))

;; The disk (P7-COMPUTER.2).
(workload (id "W-DISK-ROOT") (owner "P7-COMPUTER.2") (needs block)
  (does "Mounts its root file system from the disk, starts the distribution's own first program from there, and hashes every file.")
  (expects "The hashes of all files are the ones listed when the disk was made.")
  (found-by host-program) (derivation "The host makes the disk image from the distribution's archive and hashes each file of the archive with its own tool."))

(workload (id "W-DISK-KEEPS") (owner "P7-COMPUTER.2") (needs block)
  (does "Writes files, renames and deletes some, and powers off. A second run, started from the disk that the first one left, reads them.")
  (expects "The second run finds exactly the files that are left, with their bytes.")
  (expects "On the host a file system check of the disk finds no fault, and the files read there have the same bytes.")
  (found-by own-bytes) (derivation "The files' bytes follow a rule written in this project, so their hashes are computed on the host without any run. The check and the reading are done by e2fsprogs."))

(workload (id "W-DISK-ERRORS") (owner "P7-COMPUTER.2") (needs block)
  (does "Reads past the end of the disk, writes to a disk that may only be read, and fills a small one.")
  (expects "Each attempt ends with the error that the specification or POSIX names, and the system works on.")
  (found-by document) (derivation "VIRTIO 1.2 says which status the device returns for each, and POSIX which error a program then sees."))

;; Work on files (P7-COMPUTER.3).
(workload (id "W-FILES") (owner "P7-COMPUTER.3") (needs block)
  (does "Unpacks an archive of some thousand files, searches, sorts, counts and compresses them, and packs the result again.")
  (expects "Every list, count and hash is the one that the host's tools give for the same archive.")
  (found-by host-program) (derivation "The same steps run on the host with other implementations of the same tools. Where two implementations may differ, the step is written so that POSIX fixes the output."))

(workload (id "W-DATABASE") (owner "P7-COMPUTER.3") (needs block)
  (does "Fills a database with some ten thousand rows in many transactions, queries it, and is cut off by a power failure in the middle of one.")
  (expects "The queries give the sums that arithmetic gives for the rows.")
  (expects "After the power failure the database opens, passes its own check, and holds every transaction that was confirmed and nothing of the one that was cut.")
  (found-by own-bytes) (derivation "The rows follow a rule, so sums and counts are computed without a database. The host's SQLite reads the file from the disk."))

(workload (id "W-PROGRAM") (owner "P7-COMPUTER.3") (needs block)
  (does "Compiles a C program from source with a compiler that runs on the machine, and runs what it made.")
  (expects "The program prints what the same source prints when the host's compiler has built it.")
  (found-by host-program) (derivation "The host compiles the same source with another compiler and runs it. The source has no undefined behaviour and prints no address."))

;; The network (P7-COMPUTER.4).
(workload (id "W-NET-FETCH") (owner "P7-COMPUTER.4") (needs network) (needs block)
  (does "Gets an address, fetches a file of some megabytes from another machine, and stores it.")
  (expects "The stored file has the bytes that the other machine sent.")
  (found-by own-bytes) (derivation "The file is this project's, so its hash is known. The other machine is a recording: what it says, and when, is part of the inputs."))

(workload (id "W-NET-SERVE") (owner "P7-COMPUTER.4") (needs network) (needs block)
  (does "Serves files to another machine, which asks for several at once, asks for one that does not exist, and loses a packet on purpose.")
  (expects "The other machine receives each file whole, and the refusal for the missing one.")
  (found-by document) (derivation "The other machine is written from the protocols' own documents, and checks every packet it is sent."))

;; Starting again (P7-COMPUTER.5).
(workload (id "W-RESTART") (owner "P7-COMPUTER.5") (needs restart) (needs block) (needs network)
  (does "Restarts itself while the disk and the network are busy, twice.")
  (expects "Every device comes up in the state that its document gives for a reset.")
  (expects "The disk has what was confirmed before the restart, and nothing else of the earlier life is left.")
  (found-by other-way) (derivation "A run started cold on a copy of the same disk is the comparison: from the first instruction on, both have to give the same console."))

;; Stopping in the middle (P7-COMPUTER.6).
(workload (id "W-SNAPSHOT") (owner "P7-COMPUTER.6") (needs snapshot) (needs block) (needs network)
  (does "Is stopped at a moment when a disk request is under way, a packet waits and a timer is set. It is saved, and continued in a new process.")
  (expects "The console, the disk and everything sent are the same to the byte as in the run that was never stopped.")
  (found-by other-way) (derivation "The run that was never stopped is the comparison. The moments are drawn from a recorded seed, at least a hundred of them."))

(workload (id "W-SNAPSHOT-REFUSED") (owner "P7-COMPUTER.6") (needs snapshot)
  (does "Is given snapshots that do not fit: of another board, of another version, cut short, and with one bit changed.")
  (expects "Each is refused with its reason, before anything runs.")
  (found-by own-bytes) (derivation "The damage is done by this project, so what has to be refused is known."))

(outside (statement "A screen, a keyboard, a pointer and sound. They are a later increment (ROADMAP.md, P7)."))
(outside (statement "More than one hart. That is MC-MULTICORE's."))
(outside (statement "Speed. A step is one tick of the board's clock, so no workload says how fast a real machine would be."))
(outside (statement "The internet. The other machine is a recording, and nothing leaves the host."))
(outside (statement "Other distributions, kernels, file systems and databases than the ones a workload's run pins."))
(outside (statement "Security. The suite shows that the machine works, not that it resists an attack."))
