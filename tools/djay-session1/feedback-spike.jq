# Read-only projection of session1 recorder events. Output only changed decks.
def blank: {filter_fx: null, loop_beats: null};
def initial: {A: blank, B: blank, C: blank, D: blank};
def updates:
  if .kind == "bundle" then .elements[] | updates
  elif .kind == "message" and .types == ",s" then
    . as $m
    | (.address | capture("^/djay/(?:mixer/turntable(?<fx>[1-4])/filter/type|turntable(?<loop>[1-4])/loop/beats)$"))
    | (if .fx then [.fx, "filter_fx"] else [.loop, "loop_beats"] end) as $field
    | $m.arguments[0].value | select(type == "string" and length > 0)
    | {deck: (["A","B","C","D"][($field[0]|tonumber)-1]), field: $field[1], value: .}
  else empty end;

foreach ({"event":"start"}, inputs) as $event
  ({decks:initial};
   .rows = []
   | if ($event.event == "start" or $event.event == "reset") then
       .decks = initial | .rows = [{state:"unknown", decks:.decks}]
     elif $event.event == "datagram" then
       reduce ($event.osc | updates) as $u (.;
         if .decks[$u.deck][$u.field] == $u.value then .
         else .decks[$u.deck][$u.field] = $u.value
           | .rows += [{deck:$u.deck, last_observed:.decks[$u.deck]}]
         end)
     else . end;
   .rows[])
