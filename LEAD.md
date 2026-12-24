## 16:19Z
Two more points, seen in pictures of 42ba5067 (an arrow's Settings, Variables, 1440 and 800 wide, light and dark):
P12 The number field (MAX_PLAYERS, right-aligned) shows ":0" instead of "20": the first digit is cut on the left though the field has room. Find the cause in the kit's text field (its width, its own scroll offset or the clip around the text) and mend it there, for every right-aligned field, also while typing and with the caret at either end. A test with the bounds of the drawn text.
P13 The line "Used from the next start" stands closer to the first row than the rows stand to each other: the first row keeps the ordinary distance.
Both belong in the pictures you look at in the end.
