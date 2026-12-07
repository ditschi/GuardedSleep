# Sound model comparison (host)

Threshold: highest value keeping child recall >= 0.98 on validation. Held back = share of non-child test clips below the threshold (higher is better). Oracle columns are a diagnostic, not used for selection: the cutoff that gives child recall 0.98 on test itself, and the mean held back at that cutoff.

| model    | variant   | val cutoff | child recall (test) | held back: adult speech | music/TV | door/knock | other  | mean held back | oracle cutoff | oracle mean held back | child->music/TV | ms/clip |
| -------- | --------- | ---------- | ------------------- | ----------------------- | -------- | ---------- | ------ | -------------- | ------------- | --------------------- | --------------- | ------- |
| ced-tiny | zero-shot | 5.42e-5    | 97.4 % (n=704)      | 44.0 %                  | 66.8 %   | 85.3 %     | 64.1 % | 65.1 %         | 2.14e-5       | 56.1 %                | 1.4 %           | 49      |
| ced-tiny | head      | 9.93e-5    | 99.4 % (n=704)      | 3.3 %                   | 23.4 %   | 4.0 %      | 2.1 %  | 8.2 %          | 3.37e-2       | 52.4 %                | 2.4 %           | 49      |
| ced-mini | zero-shot | 3.40e-5    | 96.6 % (n=704)      | 48.5 %                  | 67.6 %   | 89.3 %     | 68.6 % | 68.5 %         | 1.14e-5       | 60.5 %                | 1.1 %           | 86      |
| ced-mini | head      | 8.14e-6    | 99.3 % (n=704)      | 3.9 %                   | 13.1 %   | 2.3 %      | 1.7 %  | 5.2 %          | 2.29e-2       | 45.3 %                | 2.4 %           | 86      |
| yamnet   | zero-shot | 4.70e-4    | 98.0 % (n=704)      | 47.6 %                  | 54.5 %   | 45.3 %     | 47.6 % | 48.8 %         | 5.16e-4       | 50.4 %                | 0.1 %           | 79      |
| yamnet   | head      | 7.35e-4    | 99.3 % (n=704)      | 5.8 %                   | 24.6 %   | 19.1 %     | 10.5 % | 15.0 %         | 7.39e-3       | 31.7 %                | 7.1 %           | 79      |

Child recall by test source:

- ced-tiny zero-shot: donate-a-cry 99.3 % (n=457), esc50 100.0 % (n=40), fsd50k-eval 92.8 % (n=207)
- ced-tiny head: donate-a-cry 100.0 % (n=457), esc50 100.0 % (n=40), fsd50k-eval 98.1 % (n=207)
- ced-mini zero-shot: donate-a-cry 98.7 % (n=457), esc50 100.0 % (n=40), fsd50k-eval 91.3 % (n=207)
- ced-mini head: donate-a-cry 100.0 % (n=457), esc50 100.0 % (n=40), fsd50k-eval 97.6 % (n=207)
- yamnet zero-shot: donate-a-cry 99.1 % (n=457), esc50 100.0 % (n=40), fsd50k-eval 95.2 % (n=207)
- yamnet head: donate-a-cry 99.8 % (n=457), esc50 100.0 % (n=40), fsd50k-eval 98.1 % (n=207)

**Winner: yamnet zero-shot.** Best mean held-back share with child recall >= 0.98 on test.
