# Zcmp: two registers at once, between x10 and x11 and any two of the eight saved ones.
lui x10, 0x1
addi x10, x10, 16
lui x11, 0x1
addi x11, x11, 273
cm.mvsa01 x8, x9
cm.mvsa01 x18, x19
cm.mvsa01 x20, x21
cm.mvsa01 x22, x23
cm.mvsa01 x9, x8
cm.mvsa01 x23, x18
cm.mva01s x8, x18
cm.mva01s x9, x9
cm.mva01s x23, x20
cm.mva01s x19, x22
cm.mva01s x21, x8
done:
jal x0, done
