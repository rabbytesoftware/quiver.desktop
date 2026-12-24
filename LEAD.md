## 16:19Z
Two more points, seen in pictures of 42ba5067 (an arrow's Settings, Variables, 1440 and 800 wide, light and dark):
P12 The number field (MAX_PLAYERS, right-aligned) shows ":0" instead of "20": the first digit is cut on the left though the field has room. Find the cause in the kit's text field (its width, its own scroll offset or the clip around the text) and mend it there, for every right-aligned field, also while typing and with the caret at either end. A test with the bounds of the drawn text.
P13 The line "Used from the next start" stands closer to the first row than the rows stand to each other: the first row keeps the ordinary distance.
Both belong in the pictures you look at in the end.

## 16:28Z
A change to the protocol. STATUS.md may have more than two lines: after a blank line, the text of an open question (file and line, what you'd choose and why), and at the end the report. Only about the code, in your own words, nothing from the brief. That is where questions and reports are read; answers come here. A question that is answered goes out of the file, and line 1 is WORKING again as long as you have other work.

## 17:09Z
When a stage is checked or done, STATUS.md also holds the results of its checks after the blank line: for each command, how many tests passed, failed and were skipped, or its error; and what wasn't run. This goes for the stage you marked as checked already too, with your next push of the status. No need to run anything again for it.
