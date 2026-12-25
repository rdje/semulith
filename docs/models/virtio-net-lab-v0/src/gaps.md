# What the materials do not contain

## What the specification leaves open

Twenty-five rules are open points. Some are choices that every machine makes: which address the card has, which optional features there are, how
large the queues are. Others are mistakes of a driver, which the specification forbids without saying what the device does then. The dossier's
`DOSSIER.md` lists what the model does for each, and a board that composes the device answers each with exactly one decision.

Three of them deserve a second look. A packet that arrives while the driver has no buffer ready is **lost**, as on a real wire, and the model counts
it. A program that needs every packet has to ask for it again, which is what TCP does. A packet that goes out is sent as it is, also when it is
shorter than the 60 bytes that an Ethernet wire needs. And every packet that arrives is given to the driver, whoever it was meant for.

## What the model does not have

- **The other end.** The card hands over what it sends and takes what it is given. Who is at the other end is the board's business.
- **Time.** The device does not know how long a packet needs. The board decides when it works.
- **The optional features**: check sums and segments that the card completes, buffers that are joined, a queue for commands, several pairs of
  queues, the state of the link. A driver does this work itself, and takes the link to be up.
- **The legacy interface**, which has another layout and a header that is two bytes shorter.
