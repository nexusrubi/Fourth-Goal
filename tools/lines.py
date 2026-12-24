# What the commentators say. key|voice|speed|text. Lines with the same key before the dash are picked at random.
A={
'drop':["He drops back to pass.","Back to throw.","Looking downfield.","He's got time."],
'throw':["He fires!","Throws it!","Lets it go!"],'deep':["He's going deep!","Launches it downfield!","He's airing it out!"],
'caught':["Caught by","Complete to","And it's hauled in by"],'grab':["What a catch!","Oh my goodness, what a grab!","Unbelievable catch!","He laid out for it!"],
'inc':["Incomplete.","And it falls incomplete.","Nobody there. Incomplete."],'drp':["Dropped it!","Right off his hands."],'pbu':["Broken up!","Knocked away!","Great coverage, and it's batted down."],
'hand':["Handoff to","They give it to","On the ground, it's"],
'tkl':["Brought down by","Tackled by","Stopped by"],'dwn':["And he's down.","Down he goes.","Wrapped up."],'hit':["Oh! What a hit!","Boom! He got rocked!","Oh, he laid the wood!","Wow! He got absolutely leveled!"],
'first':["First down!","Moves the chains!","And that'll be a first down."],'none':["No gain.","Nothing doing there."],
'juke':["Makes him miss!","Oh, he broke his ankles!","What a move!"],'spin':["Spins away!","Beautiful spin move!"],'stiff':["Stiff arm!","Shoves him away!"],'truck':["Runs him right over!","Oh, he trucked him!"],
'open':["He's got room!","Look at him go!","He's in the open field!"],'gone':["He could go all the way!","Nobody's gonna catch him!","He's gone!"],
'td':["Touchdown!","He's in! Touchdown!","Into the end zone! Touchdown!"],'sack':["Sacked!","He's brought down in the backfield!","Down he goes! It's a sack!"],
'fum':["Fumble! The ball is loose!","He lost the football!","Ball's out!"],'pick':["Intercepted!","It's picked off!","Oh, he threw it right to him! Interception!"],'recd':["And the defense recovers!","Turnover!"],'reco':["The offense falls on it."],
'd2':["Second down.","Bring up second down."],'d3':["Third down.","Here's a big third down."],'d4':["Fourth down.","That brings up fourth down."],'goal':["First and goal!"],'tod':["They're stopped! Turnover on downs!"],
'punt':["The punt is away.","He gets off a good one."],'fgup':["The kick is up.","Here's the kick."],'good':["It is good!","Right down the middle!"],'nogood':["No good! He missed it!","It's wide! No good!"],'xp':["The extra point is good."],
'safety':["He's caught in the end zone! Safety!"],'oob':["Out of bounds.","He steps out."],
'q1':["And that'll do it for the first quarter."],'q2':["And that's halftime."],'q3':["That's the end of the third quarter."],'ot':["We are going to overtime!"],'two':["Two minutes to go."],
'win':["And that's the ballgame! What a win!","It's over! What a finish!"],'final':["And that's your final."],
'net0':["Good evening, everybody, and welcome to Sunday Night Football!"],'net2':["Hello, everybody, and welcome in! It's football on the biggest stage!"],'net3':["Good evening, and welcome to Thursday Night Football!"],'net4':["Good afternoon, everybody, and welcome to football on a Sunday!"],'net5':["Hello, friends, and welcome to Sunday football!"],'net6':["Are you ready? It's Monday Night Football!"],'netp':["It's playoff football, everybody! Win, or go home!"],'neth':["Hello, everybody, and welcome to Fourth and Goal!"],
'at':["take on the","visit the","are on the road against the"],'the':["The"],'kick':["Let's kick it off!","Here we go!"],'you':["All eyes on this man today."],'bigg':["Welcome to the biggest game of them all!"],
}
B={
'crun':["That's just great blocking up front.","He saw the hole and hit it hard. That's how you run the football.","You love that vision. He never stopped his feet.","That's hard-nosed football right there."],
'cpass':["That's pitch and catch. They make it look easy.","Great timing. That ball was out before he made his break.","He put that right on the money.","You can't leave him that open. Not in this league."],
'cbig':["Wow! That is why he gets paid the big bucks.","You just can't teach that kind of speed.","That's one for the highlight reel.","Somebody missed an assignment, and they made them pay."],
'chit':["You felt that one up here in the booth.","That's a clean shot. He'll remember that one tomorrow.","Woo! That's old school football!"],
'csack':["He had nowhere to go. The pocket just collapsed.","You gotta get rid of that football.","That's all effort. He just wanted it more."],
'cto':["That's a killer. You cannot give the ball away.","He's gonna want that one back.","That could be the play of the game."],
'ctd':["You draw it up on the chalkboard, and that's exactly how it looks.","This place is going crazy!","That's what great players do. They find the end zone."],
'cinc':["I think he had a man open on the other side.","That one got away from him a little bit.","The timing was just a little off there."],
'c3':["This is where the great ones show up.","Watch for the blitz here.","They need this one."],
'cgen':["I'm telling you, this one's gonna be a good one.","Both of these teams came ready to play."],
'cno':["That defense is not messing around.","They had that sniffed out from the start."],
}
N=[]
for i in range(1,41): N.append((f'g{i}',f"a gain of {i}."))
for i in range(41,100): N.append((f'g{i}',f"{i} yards!"))
for i in range(1,21): N.append((f'l{i}',f"a loss of {i}."))
def every():
    o=[]
    for k,l in A.items():
        for j,t in enumerate(l): o.append((f'{k}-{j}','am_michael',1.12 if k not in('net0','net2','net3','net4','net5','net6','netp','neth') else 1.05,t))
    for k,l in B.items():
        for j,t in enumerate(l): o.append((f'{k}-{j}','am_fenrir',1.08,t))
    for k,t in N: o.append((f'{k}-0','am_michael',1.12,t))
    A_='/home/user/fourth-goal/assets/'
    for l in open(A_+'teams.txt'):
        f=l.rstrip('\n').split('|')
        if l[0]!='#' and len(f)>5: o.append((f'T{f[0]}-0','am_michael',1.08,f[2]+'!'))
    names=sorted({l.split('|')[5] for l in open(A_+'rosters.txt') if l[0]!='#'})
    import re
    for n in names: o.append((f'N{n}-0','am_michael',1.05,re.sub(r' (Jr\.|Sr\.|II|III|IV|V)$','',n)+'.'))
    return o
