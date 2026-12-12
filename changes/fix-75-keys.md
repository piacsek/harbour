kind: fix

- Esc pressed twice quickly reaches a session as two Escs, and Alt+Left sent as `ESC ESC [ D`
  arrives as Esc then Left instead of Esc and the text `[D`.
- Alt+Shift+O and Alt+[ reach a session, and the key typed after them is no longer lost.
- An Esc at the end of a long burst of input, such as a mouse drag, is no longer held and merged
  with the next key as Alt.
- In the sidebar, a key held with Alt or Ctrl no longer runs the action of the key alone:
  Alt+Shift+X no longer asks to end a session, Ctrl+N no longer starts one and Alt+J or Alt+K no
  longer move a card.
- A `[keys]` setting that puts `new`, `end` or `close` on `j`, `k`, `J` or `K` is refused naming
  what that key does, such as `"J" moves the card down`.
