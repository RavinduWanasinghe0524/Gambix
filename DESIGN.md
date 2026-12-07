# Gambix analysis board

Gambix serves chess players who want to try a move and understand what it
changes. The board occupies the largest area. The adjacent column follows
the player's questions in order: whose turn it is, what the engine thinks,
which tactics the position contains, and how the game reached it.

Use a dark slate background, muted green board squares and amber focus
indicators. Keep the piece glyphs local so the board works without a font
service. Use Source Sans 3 for controls and STIX Two Text for headings,
with system fallbacks. Keep move notation and square names as selectable text.

Each square is a keyboard-focusable button named by its coordinate and
occupant. Selected pieces have an inset outline. Legal destinations have a
corner ring and an accessible label. Below 720 pixels the analysis panel
moves below the board. Keep the board square in both layouts.
