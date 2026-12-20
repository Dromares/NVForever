# Does an NPC whose topic list holds a Goodbye line that hands something over still offer a plain Goodbye?

Priority: P2
Needs: Tale of Two Wastelands (or Fallout 3) with a save in Girdershade, Sierra
Petrovita's quest MS05 at objective 20 or later and a few Nuka-Cola Quantum in the
inventory; a person at the keyboard; screenshots of the dialogue menu
Spec: #9159, [dialogue.md](../../spec-notes/dialogue.md) "GOODBYE"

The GOODBYE topic is offered last when no listed topic says goodbye [documented: GECK
wiki, Quest and Dialogue Tutorial; Conversation Tab: it is also what NPCs say when the
player leaves the menu]. Ours: only a listed Goodbye line that does nothing but leave (no
result script with a statement, begin or end, no choices, follow-ups or Add Topics;
`fnv_game::Game::choice_only_leaves`) takes the GOODBYE topic's place; one that acts
(Sierra's Quantum hand-in, MS05TLNukaCola, Goodbye flag and no end script) leaves her
GOODBYE lines (MS05 0x0A0483B4-0x0A0483B8 in TTW)
offered beside it, and the menu's exit key says that line [hypothesis, #9159]. Before,
any Goodbye line without an end script took its place, and the only way out handed the
Quantum over.

In the original: talk to Sierra while carrying Quantum and get to her topic list.
Screenshot the list. Then leave the menu with the exit key (Tab on the keyboard) and see
whether the Quantum count drops.

Report: whether a plain goodbye row is listed beside the hand-in row, what Sierra says when
the menu is left with the exit key, and the Quantum count before and after. If the list
has no plain goodbye, also whether the exit key works at all there.
