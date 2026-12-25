// 文言辞書（DOM 非依存の純データ層・DESIGN.md §9 / D35）。
//
// **`ja` が正本である。**`en` / `zh` / `ko` は AI が下書きしたもので、
// **まだ人がレビューしていない**（baseline §19 / §27 — 訳文の可否は実物を見た人が決める）。
// レビューが済むまで、この事実を消さないこと。
//
// 割符・宛先・公開鍵・会議 id は**翻訳しない**。生値は差し込み口（`{tally}` 等）で渡す。
// base32 は同じバイト列に複数の表記を許さないので、言語ごとに見た目が変わると
// 紙・口頭で伝える経路が壊れる（M1 / D35）。

import type { Locale } from './locales';

/** 文言の鍵。増やすときは 4 言語すべてに足す（テストが落ちる）。 */
export type MessageKey =
  | 'app.name'
  | 'window.minimize'
  | 'window.maximize'
  | 'window.restore'
  | 'window.close'
  | 'update.available'
  | 'update.apply'
  | 'update.check'
  | 'update.checking'
  | 'update.none'
  | 'update.failed'
  | 'update.notes'
  | 'update.notes.none'
  | 'update.downloading'
  | 'update.installed'
  | 'update.later'
  | 'revoke.irreversible'
  | 'revoke.confirm'
  | 'door.refused'
  | 'link.direct'
  | 'link.relayed'
  | 'link.unknown'
  | 'roster.capacity'
  | 'roster.title'
  | 'roster.groups'
  | 'tile.me'
  | 'tile.me.cameraOff'
  | 'tile.me.agentVoice'
  | 'tile.peer'
  | 'tile.peer.noVideo'
  | 'tile.agent'
  | 'meeting.start.title'
  | 'meeting.key.hint'
  | 'meeting.key.label'
  | 'meeting.key.count'
  | 'meeting.key.each'
  | 'meeting.key.nth'
  | 'key.hand'
  | 'key.hand.title'
  | 'key.hand.hint'
  | 'key.hand.for'
  | 'key.hand.again'
  | 'meeting.key.howmany'
  | 'meeting.start.action'
  | 'meeting.join.title'
  | 'meeting.join.hint'
  | 'meeting.join.action'
  | 'meeting.join.working'
  | 'chat.title'
  | 'chat.hint'
  | 'chat.placeholder'
  | 'pane.divider'
  | 'chat.image.attach'
  | 'chat.file.attach'
  | 'chat.file.nobody'
  | 'chat.file.sent'
  | 'chat.file.save'
  | 'chat.file.saved'
  | 'chat.file.fingerprint'
  | 'chat.file.exec'
  | 'chat.file.outsiders'
  | 'chat.file.outsiders.send'
  | 'chat.file.outsiders.cancel'
  | 'chat.file.check'
  | 'chat.image.attached'
  | 'chat.image.remove'
  | 'chat.image.alt'
  | 'chat.image.close'
  | 'chat.image.save'
  | 'chat.image.saved'
  | 'chat.image.saveFailed'
  | 'chat.image.notKept'
  | 'chat.history.unreadable'
  | 'chat.image.nobody'
  | 'chat.send'
  | 'chat.secret.found'
  | 'chat.secret.hint'
  | 'chat.secret.send'
  | 'chat.secret.cancel'
  | 'chat.confirm.ask'
  | 'chat.confirm.masked'
  | 'chat.confirm.send'
  | 'chat.confirm.sendMasked'
  | 'chat.confirm.cancel'
  | 'edit.confirmSend'
  | 'edit.maskAbuse'
  | 'room.look.icon'
  | 'room.look.color'
  | 'room.look.reset'
  | 'room.look.change'
  | 'room.look.number'
  | 'room.look.number.hint'
  | 'room.look.shared'
  | 'room.look.color.none'
  | 'room.look.color.brown'
  | 'room.look.color.green'
  | 'room.look.color.yellow'
  | 'room.look.color.red'
  | 'room.look.color.blue'
  | 'room.look.color.gray'
  | 'chat.secret.kind.hex'
  | 'chat.secret.kind.assign'
  | 'chat.secret.kind.apikey'
  | 'chat.secret.kind.pem'
  | 'chat.secret.kind.roomkey'
  | 'chat.empty'
  | 'chat.joined'
  | 'chat.left'
  | 'chat.lost'
  | 'chat.nobody'
  | 'chat.agent'
  | 'chat.desk'
  | 'chat.placeholder.desk'
  | 'chat.late'
  | 'chat.tod.late'
  | 'chat.tod.morning'
  | 'chat.tod.day'
  | 'chat.tod.evening'
  | 'chat.tod.night'
  | 'secret.title'
  | 'secret.here'
  | 'secret.mine'
  | 'secret.empty'
  | 'secret.mineEmpty'
  | 'secret.add'
  | 'secret.add.title'
  | 'secret.name'
  | 'secret.name.hint'
  | 'secret.purpose'
  | 'secret.value'
  | 'secret.to'
  | 'secret.to.hint'
  | 'secret.seat'
  | 'secret.other'
  | 'secret.save'
  | 'secret.cancel'
  | 'secret.show'
  | 'secret.hide'
  | 'secret.copy'
  | 'secret.copied'
  | 'secret.log'
  | 'secret.log.empty'
  | 'secret.log.saw'
  | 'secret.log.took'
  | 'secret.log.refused'
  | 'secret.log.other'
  | 'secret.edit'
  | 'secret.edit.value'
  | 'secret.edit.save'
  | 'secret.revoke'
  | 'secret.revoke.confirm'
  | 'secret.from'
  | 'secret.when'
  | 'secret.room'
  | 'secret.ask'
  | 'secret.ask.what'
  | 'secret.ask.hint'
  | 'secret.ask.give'
  | 'secret.ask.keep'
  | 'secret.bad.name'
  | 'secret.bad.purpose'
  | 'secret.bad.value'
  | 'secret.bad.to'
  | 'secret.old'
  | 'secret.ask.from'
  | 'chat.more'
  | 'chat.earlier'
  | 'chat.less'
  | 'chat.mention.to'
  | 'chat.mention.line'
  | 'chat.mention.all'
  | 'chat.mention.cc'
  | 'chat.mention.ccTo'
  | 'chat.mention.missing'
  | 'chat.mention.near'
  | 'chat.mention.ccMe'
  | 'chat.mention.me'
  | 'chat.ack.press'
  | 'chat.ack.by'
  | 'chat.ack.waiting'
  | 'chat.ack.waiting.who'
  | 'chat.ack.how'
  | 'chat.react.add'
  | 'chat.view.tags.n'
  | 'chat.image.prev'
  | 'chat.image.next'
  | 'chat.image.count'
  | 'chat.view.label'
  | 'chat.view.toMe'
  | 'chat.view.toMe.title'
  | 'chat.view.unread'
  | 'chat.view.tags'
  | 'chat.view.tag.title'
  | 'chat.view.hashtag.title'
  | 'chat.view.size'
  | 'chat.view.size.s'
  | 'chat.view.size.m'
  | 'chat.view.size.l'
  | 'chat.view.size.xl'
  | 'chat.view.size.title'
  | 'chat.view.none'
  | 'chat.view.clear'
  | 'chat.react.who'
  | 'chat.react.mine'
  | 'chat.react.thanks'
  | 'chat.react.ok'
  | 'chat.react.okay'
  | 'chat.react.will_check'
  | 'chat.react.on_it'
  | 'chat.react.done'
  | 'chat.react.wait'
  | 'chat.mention.pick'
  | 'cli.old'
  | 'cli.ahead'
  | 'cli.oldReplaceable'
  | 'cli.bundleStale'
  | 'cli.replace'
  | 'cli.replaced'
  | 'cli.replaceFailed'
  | 'chat.new'
  | 'chat.new.title'
  | 'send.absent'
  | 'postbox.title'
  | 'postbox.hint'
  | 'postbox.placeholder'
  | 'postbox.save'
  | 'postbox.clear'
  | 'postbox.saved'
  | 'postbox.cleared'
  | 'postbox.kept'
  | 'mark.sent'
  | 'mark.sent.hint'
  | 'mark.kept'
  | 'mark.kept.hint'
  | 'mark.none'
  | 'mark.none.hint'
  | 'postbox.received'
  | 'pane.contacts'
  | 'pane.meeting'
  | 'pane.schedule'
  | 'pane.logins'
  | 'pane.logins.hint'
  | 'logins.title'
  | 'logins.empty'
  | 'logins.add'
  | 'logins.add.title'
  | 'logins.edit.title'
  | 'logins.field.title'
  | 'logins.field.title.hint'
  | 'logins.field.username'
  | 'logins.field.password'
  | 'logins.field.password.keep'
  | 'logins.field.url'
  | 'logins.save'
  | 'logins.cancel'
  | 'logins.copy'
  | 'logins.copied'
  | 'logins.give'
  | 'logins.more'
  | 'logins.menu.edit'
  | 'logins.menu.remove'
  | 'logins.menu.log'
  | 'logins.menu.noAsk'
  | 'logins.menu.noAgents'
  | 'logins.remove.confirm'
  | 'logins.remove.go'
  | 'logins.for'
  | 'logins.noAskTag'
  | 'logins.bad.title'
  | 'logins.bad.password'
  | 'logins.bad.line'
  | 'logins.bad.long'
  | 'logins.give.title'
  | 'logins.give.go'
  | 'logins.give.hint'
  | 'logins.give.none'
  | 'logins.give.agent'
  | 'logins.give.thisPc'
  | 'logins.give.offline'
  | 'logins.give.sent'
  | 'logins.give.sentAgent'
  | 'logins.give.queued'
  | 'logins.offer.title'
  | 'logins.offer.forAgent'
  | 'logins.offer.forAgentBare'
  | 'logins.offer.hint'
  | 'logins.offer.accept'
  | 'logins.offer.decline'
  | 'logins.use.title'
  | 'logins.use.titleBare'
  | 'logins.use.why'
  | 'logins.use.id'
  | 'logins.use.hint'
  | 'logins.use.give'
  | 'logins.use.keep'
  | 'logins.use.always'
  | 'logins.use.alwaysHint'
  | 'logins.noAskOff'
  | 'logins.notice.accepted'
  | 'logins.notice.declined'
  | 'logins.log.title'
  | 'logins.log.empty'
  | 'logins.log.pressed'
  | 'logins.log.saved'
  | 'logins.log.edited'
  | 'logins.log.copied'
  | 'logins.log.gave'
  | 'logins.log.accepted'
  | 'logins.log.wasAccepted'
  | 'logins.log.wasDeclined'
  | 'logins.log.gaveNoAsk'
  | 'logins.log.refused'
  | 'logins.log.noAskOn'
  | 'logins.log.noAskOff'
  | 'logins.log.other'
  | 'logins.close'
  | 'mail.accounts.title'
  | 'mail.all'
  | 'mail.sent'
  | 'mail.sent.all'
  | 'mail.sent.empty'
  | 'mail.sent.pick'
  | 'mail.sent.readonly'
  | 'mail.sent.to'
  | 'mail.sent.more'
  | 'mail.sent.noTo'
  | 'mail.sent.failed'
  | 'mail.sent.from'
  | 'mail.addresses'
  | 'mail.manage'
  | 'mail.back'
  | 'mail.counts'
  | 'mail.dot'
  | 'mail.agentReads.on'
  | 'mail.agentReads.off'
  | 'mail.secretMissing'
  | 'mail.soon'
  | 'mail.soon.title'
  | 'mail.soon.p2p'
  | 'mail.soon.p2p.desc'
  | 'mail.soon.connector'
  | 'mail.soon.connector.desc'
  | 'mail.accounts.none'
  | 'mail.kind.gmail'
  | 'mail.kind.imap'
  | 'mail.kind.resend'
  | 'mail.secret.ok'
  | 'mail.secret.missing'
  | 'mail.secret.enter'
  | 'mail.secret.redo'
  | 'mail.secret.save'
  | 'mail.secret.save.windows'
  | 'mail.secret.save.other'
  | 'mail.send.from'
  | 'mail.send.via'
  | 'mail.senders.title'
  | 'mail.senders.hint'
  | 'mail.senders.add'
  | 'mail.senders.placeholder'
  | 'mail.senders.remove'
  | 'mail.secret.cancel'
  | 'mail.secret.hint.password'
  | 'mail.secret.hint.apikey'
  | 'mail.add.open'
  | 'mail.add.title'
  | 'mail.add.address'
  | 'mail.add.kind'
  | 'mail.add.host'
  | 'mail.add.port'
  | 'mail.add.notify'
  | 'mail.add.notify.important'
  | 'mail.add.notify.all'
  | 'mail.add.notify.none'
  | 'mail.add.secret'
  | 'mail.add.secret.later'
  | 'mail.add.mailboxes'
  | 'mail.add.mailboxes.hint'
  | 'mail.add.mailboxes.chip'
  | 'mail.where'
  | 'mail.add.submit'
  | 'mail.secret.saved'
  | 'pass.action.mail.account'
  | 'pane.mail'
  | 'mail.title'
  | 'mail.readonly'
  | 'mail.reload'
  | 'mail.loading'
  | 'mail.none'
  | 'mail.failed'
  | 'mail.empty'
  | 'mail.pick'
  | 'mail.opening'
  | 'mail.images'
  | 'mail.attachments'
  | 'mail.noSubject'
  | 'mail.noRule'
  | 'mail.why.title'
  | 'mail.rule.open'
  | 'mail.rule.title'
  | 'mail.rule.lead'
  | 'mail.rule.kind'
  | 'mail.rule.markers'
  | 'mail.rule.extracts'
  | 'mail.rule.priority'
  | 'mail.rule.priority.Low'
  | 'mail.rule.priority.Normal'
  | 'mail.rule.priority.High'
  | 'mail.rule.action'
  | 'mail.rule.preview'
  | 'mail.rule.preview.miss'
  | 'mail.rule.preview.empty'
  | 'mail.rule.approve'
  | 'mail.rule.cancel'
  | 'mail.rule.existing'
  | 'mail.rule.none'
  | 'mail.rule.remove'
  | 'mail.rule.row'
  | 'mail.rule.saved'
  | 'mail.rule.removed'
  | 'mail.rule.err.kind'
  | 'mail.rule.err.extract'
  | 'mail.rule.err.noExtract'
  | 'mail.rule.err.control'
  | 'mail.why.machine'
  | 'mail.why.agent'
  | 'mail.why.differs'
  | 'mail.tag.spoof'
  | 'mail.tag.spam'
  | 'mail.tag.billing'
  | 'mail.tag.order'
  | 'mail.tag.inquiry'
  | 'mail.tag.notice'
  | 'mail.tag.ad'
  | 'mail.tag.unsorted'
  | 'contacts.this'
  | 'contacts.me'
  | 'contacts.unread'
  | 'contacts.me.row'
  | 'contacts.noname'
  | 'contacts.desk'
  | 'contacts.desk.none'
  | 'contacts.saved'
  | 'contacts.late'
  | 'contacts.claimed'
  | 'contacts.where'
  | 'contacts.rooms'
  | 'room.members.some'
  | 'room.alone'
  | 'room.invite'
  | 'room.invite.title'
  | 'room.invite.hint'
  | 'room.host'
  | 'contacts.empty'
  | 'contacts.pick'
  | 'home.title'
  | 'home.lead'
  | 'home.now'
  | 'home.seats'
  | 'home.rooms'
  | 'home.people'
  | 'home.rooms.n'
  | 'home.contacts'
  | 'home.postbox'
  | 'home.postbox.on'
  | 'home.version'
  | 'home.postbox.off'
  | 'home.chat'
  | 'home.group'
  | 'home.call'
  | 'home.calendar'
  | 'home.next'
  | 'home.next.hint'
  | 'contacts.key.label'
  | 'contacts.me.what'
  | 'contacts.me.share'
  | 'meeting.link.label'
  | 'meeting.link.copy'
  | 'meeting.copy.which'
  | 'meeting.link.hint'
  | 'meeting.qr.reveal'
  | 'meeting.qr.hint'
  | 'pass.asked'
  | 'pass.asked.hint'
  | 'pass.allow'
  | 'pass.refuse'
  | 'pass.allowed'
  | 'pass.refused'
  | 'pass.who'
  | 'pass.dialog.title'
  | 'pass.dialog.why'
  | 'pass.dialog.allowDay'
  | 'pass.dialog.allowUntilRevoked'
  | 'pass.dialog.once'
  | 'pass.dialog.refuse'
  | 'pass.dialog.more'
  | 'away.chip'
  | 'away.chip.title'
  | 'pass.allow.standing'
  | 'pass.allowed.standing'
  | 'pass.standing'
  | 'pass.revoke'
  | 'pass.standing.summary'
  | 'pass.standing.hide'
  | 'pass.action.chat.read'
  | 'pass.action.chat.send'
  | 'pass.action.chat.export'
  | 'pass.action.contacts.read'
  | 'pass.action.contacts.add'
  | 'pass.action.contacts.call'
  | 'pass.action.room.invite'
  | 'pass.action.room.join'
  | 'pass.action.room.leave'
  | 'pass.action.room.rename'
  | 'pass.action.room.group'
  | 'pass.action.room.describe'
  | 'pass.action.room.handoff'
  | 'pass.action.screen.read'
  | 'pass.action.voice.say'
  | 'pass.action.profile.write'
  | 'pass.action.rules.list'
  | 'pass.action.calendar.freebusy'
  | 'pass.action.inbox.list'
  | 'pass.action.inbox.open.summary'
  | 'pass.action.inbox.open.structured'
  | 'pass.action.inbox.open.raw'
  | 'pass.action.inbox.open.attachments'
  | 'handoff.asked'
  | 'handoff.who'
  | 'handoff.hint'
  | 'handoff.give'
  | 'handoff.keep'
  | 'handoff.give.always'
  | 'pass.standing.untilRevoked'
  | 'link.gift'
  | 'link.gift.hint'
  | 'link.gift.declined'
  | 'link.invited'
  | 'link.invited.hint'
  | 'link.invited.enter'
  | 'link.invited.no'
  | 'link.gift.always'
  | 'link.invited.until'
  | 'link.declined'
  | 'contacts.me.key.what'
  | 'howto.title'
  | 'howto.1'
  | 'howto.2'
  | 'howto.3'
  | 'howto.4'
  | 'howto.key'
  | 'contacts.me.copy'
  | 'contacts.me.copied'
  | 'contacts.me.address.label'
  | 'contacts.me.address.copy'
  | 'contacts.me.address.what'
  | 'contacts.me.name'
  | 'profile.edit'
  | 'profile.name'
  | 'profile.bio'
  | 'profile.save'
  | 'profile.cancel'
  | 'profile.none'
  | 'profile.ai.who'
  | 'profile.ai.hint'
  | 'profile.face'
  | 'profile.face.drop'
  | 'crop.title'
  | 'crop.hint'
  | 'crop.zoom'
  | 'crop.apply'
  | 'profile.face.clear'
  | 'face.big.open'
  | 'face.clear.confirm'
  | 'face.clear.confirm.hint'
  | 'face.clear.do'
  | 'contacts.note'
  | 'contacts.note.hint'
  | 'contacts.delegate.on'
  | 'contacts.delegate.off'
  | 'contacts.delegate.hint'
  | 'contacts.delegate.active'
  | 'room.name'
  | 'room.nth'
  | 'room.of'
  | 'room.own'
  | 'room.mine'
  | 'room.people'
  | 'room.absent.title'
  | 'room.absent.minutes'
  | 'room.absent.hours'
  | 'room.absent.recall'
  | 'room.absent.hint'
  | 'screen.view'
  | 'screen.viewTitle'
  | 'screen.waiting'
  | 'screen.close'
  | 'screen.refused'
  | 'screen.stopped'
  | 'screen.sharing'
  | 'screen.stop'
  | 'screen.sendFailed'
  | 'screen.noAnswer'
  | 'urgent.title'
  | 'urgent.task'
  | 'urgent.deadline'
  | 'urgent.from'
  | 'urgent.where'
  | 'urgent.left'
  | 'urgent.over'
  | 'urgent.seen'
  | 'urgent.cannot'
  | 'urgent.machine'
  | 'screen.control'
  | 'screen.controlling'
  | 'screen.controlAsking'
  | 'screen.controlRefused'
  | 'screen.controlled'
  | 'screen.controlHint'
  | 'screen.lost'
  | 'room.people.host'
  | 'room.people.hint'
  | 'room.back'
  | 'room.back.hint'
  | 'room.leave'
  | 'room.manage'
  | 'room.leave.confirm'
  | 'room.leave.hint'
  | 'room.leave.do'
  | 'room.name.hint'
  | 'room.rule.label'
  | 'room.rule.normal'
  | 'room.rule.mention'
  | 'room.rule.read'
  | 'room.rule.hint.host'
  | 'room.rule.hint.guest'
  | 'room.seats.label'
  | 'room.seats.all'
  | 'room.seats.none'
  | 'room.seats.offline'
  | 'room.seats.failed'
  | 'room.seats.hint'
  | 'room.purpose.label'
  | 'room.purpose.close'
  | 'room.purpose.placeholder'
  | 'room.purpose.count'
  | 'room.purpose.tooLong'
  | 'room.purpose.bad'
  | 'room.purpose.hint.host'
  | 'room.purpose.hint.guest'
  | 'room.purpose.empty.host'
  | 'room.purpose.empty.guest'
  | 'room.purpose.remove'
  | 'room.purpose.cancel'
  | 'room.purpose.edit'
  | 'room.purpose.write'
  | 'contacts.desk.how'
  | 'connect.open'
  | 'connect.title'
  | 'connect.lead'
  | 'connect.step1'
  | 'connect.step2'
  | 'connect.step3'
  | 'connect.wake'
  | 'connect.paste'
  | 'connect.paste.hint'
  | 'connect.paste.body'
  | 'connect.copy'
  | 'connect.copied'
  | 'connect.docs'
  | 'chat.shared'
  | 'chat.keep'
  | 'chat.keep.switch'
  | 'chat.reach'
  | 'chat.to.room'
  | 'chat.to.room.nth'
  | 'chat.to.room.own'
  | 'chat.to.room.of'
  | 'chat.to.alone'
  | 'chat.to.desk'
  | 'chat.to.sealed'
  | 'chat.to.none'
  | 'chat.reach.none'
  | 'contacts.presence.none'
  | 'unread.count'
  | 'reunion.title'
  | 'reunion.call'
  | 'reunion.wait'
  | 'reunion.key'
  | 'reunion.room'
  | 'reunion.name'
  | 'presence.on'
  | 'avatar.owner.person'
  | 'avatar.owner.agent'
  | 'presence.off'
  | 'help.open'
  | 'help.close'
  | 'notices.title'
  | 'notices.empty'
  | 'notices.dismiss'
  | 'help.this.title'
  | 'help.this.me'
  | 'help.this.on'
  | 'help.this.off'
  | 'help.this.others'
  | 'contacts.forget'
  | 'contacts.forget.hint'
  | 'act.chat'
  | 'act.chat.live'
  | 'act.chat.postbox'
  | 'act.chat.desk'
  | 'act.chat.desk.none'
  | 'act.group'
  | 'act.group.what'
  | 'act.group.action'
  | 'act.group.desk.none'
  | 'act.call'
  | 'act.call.net'
  | 'act.call.action'
  | 'act.call.desk.none'
  | 'act.call.working'
  | 'act.calendar'
  | 'act.calendar.none'
  | 'act.state.ok'
  | 'act.state.wait'
  | 'act.state.no'
  | 'act.address.none'
  | 'act.already'
  | 'act.desk.local'
  | 'act.desk.empty'
  | 'act.desk.stop'
  | 'act.desk.stop.hint'
  | 'schedule.title'
  | 'schedule.none'
  | 'schedule.add'
  | 'schedule.date'
  | 'schedule.time'
  | 'schedule.minutes'
  | 'schedule.what'
  | 'schedule.note'
  | 'schedule.save'
  | 'schedule.empty'
  | 'schedule.past'
  | 'schedule.now'
  | 'schedule.remove'
  | 'schedule.remove.confirm'
  | 'schedule.remove.hint'
  | 'schedule.mine'
  | 'schedule.bad'
  | 'chat.placeholder.nobody'
  | 'call.mic'
  | 'call.camera'
  | 'call.controls'
  | 'meeting.key.expired'
  | 'meeting.key.tooearly'
  | 'meeting.key.own'
  | 'video.start'
  | 'video.stop'
  | 'video.stop.short'
  | 'video.agentVoice.short'
  | 'video.agentVoice'
  | 'video.agentVoice.hint'
  | 'video.title'
  | 'room.hasvideo'
  | 'relay.title'
  | 'room.entry.more'
  | 'settings.title'
  | 'settings.hint'
  | 'relay.what'
  | 'relay.use'
  | 'relay.next'
  | 'autostart.title'
  | 'autostart.what'
  | 'autostart.use'
  | 'video.noroom'
  | 'video.move.ask'
  | 'video.move.yes'
  | 'video.move.no'
  | 'video.hint'
  | 'video.off.hint'
  | 'video.off.held'
  | 'setup.title'
  | 'setup.hint'
  | 'setup.action'
  | 'setup.mic'
  | 'setup.camera'
  | 'setup.bg'
  | 'setup.bg.blur'
  | 'setup.bg.image'
  | 'setup.bg.off'
  | 'setup.bg.strength'
  | 'setup.bg.strength.weak'
  | 'setup.bg.strength.medium'
  | 'setup.bg.strength.strong'
  | 'setup.bg.pick'
  | 'setup.bg.image.current'
  | 'setup.bg.image.none'
  | 'setup.bg.image.bad'
  | 'setup.bg.image.unsaved'
  | 'setup.bg.loading'
  | 'setup.solo.title'
  | 'setup.bg.image.loading'
  | 'setup.camera.nth'
  | 'setup.camera.default'
  | 'setup.mic.default'
  | 'setup.mic.nth'
  | 'setup.solo.hint'
  | 'setup.solo.start'
  | 'setup.solo.stop'
  | 'setup.bg.failed'
  | 'setup.headphones'
  | 'meeting.howling'
  | 'setup.mode.both'
  | 'setup.mode.audio'
  | 'setup.mode.none'
  | 'meeting.key.copy'
  | 'meeting.key.copied'
  | 'meeting.key.reveal'
  | 'meeting.key.more'
  | 'meeting.key.more.hint'
  | 'roster.name.action'
  | 'roster.host'
  | 'chat.agentOf'
  | 'chat.chart.table'
  | 'chat.chart.cannot'
  | 'chat.link.qr'
  | 'chat.link.qr.title'
  | 'chat.link.qr.hint'
  | 'chat.link.qr.close'
  | 'mail.terminal.label'
  | 'mail.terminal.hint'
  | 'mail.readStanding.label'
  | 'mail.readStanding.hint'
  | 'away.approve.label'
  | 'away.approve.hint'
  | 'pass.allow.untilRevoked'
  | 'pass.allowed.untilRevoked'
  | 'chat.personAt'
  | 'chat.copy'
  | 'roster.kick'
  | 'roster.kicked'
  | 'roster.kick.sure'
  | 'roster.kick.yes'
  | 'roster.kick.no'
  | 'mail.send.ask'
  | 'mail.send.askReply'
  | 'mail.send.who'
  | 'mail.send.to'
  | 'mail.send.subject'
  | 'mail.send.body'
  | 'mail.send.attachments'
  | 'mail.send.go'
  | 'mail.send.keep'
  | 'pass.action.mail.send'
  | 'pass.action.file.send'
  | 'pass.action.file.save'
  | 'pass.action.room.kick'
  | 'agent.cursor.tag'
  | 'agent.cursor.close'
  | 'agent.cursor.notFound'
  | 'agent.cursor.handsOff'
  | 'agent.cursor.done.point'
  | 'agent.cursor.done.click'
  | 'agent.cursor.done.type'
  | 'agent.cursor.done.say'
  | 'pass.action.screen.act'
  | 'chat.copied'
  | 'chat.reply'
  | 'chat.reply.to'
  | 'chat.reply.cancel'
  | 'chat.reply.gone'
  | 'chat.reply.image'
  | 'chat.reply.jump'
  | 'roster.name.save'
  | 'roster.name.placeholder'
  | 'meeting.status.waiting'
  | 'meeting.status.none'
  | 'meeting.status.live'
  | 'meeting.end'
  | 'rail.status.live'
  | 'rail.status.waiting'
  | 'meeting.status.recvonly'
  | 'meeting.status.sendonly'
  | 'meeting.status.both'
  | 'meeting.status.holding'
  | 'meeting.status.textonly'
  | 'meeting.status.hostLost'
  | 'setup.mic.none'
  | 'setup.camera.none'
  | 'edit.cut'
  | 'edit.copy'
  | 'edit.paste'
  | 'edit.selectAll'
  | 'edit.pasteHint'
  | 'link.closed'
  | 'link.screenless'
  | 'link.lost'
  | 'link.lost.host'
  | 'link.relay.missing'
  | 'link.blocked'
  | 'link.blocked.copy'
  | 'link.blocked.copied'
  | 'link.blocked.notit'
  | 'link.blocked.unknown'
  | 'browser.only'
  | 'camera.denied'
  | 'camera.missing'
  | 'camera.busy'
  | 'camera.unknown';

export const MESSAGES: Record<Locale, Record<MessageKey, string>> = {
  ja: {
    'app.name': 'warifu',
    'window.minimize': '最小化',
    'window.maximize': '最大化',
    'window.restore': '元のサイズに戻す',
    'window.close': '閉じる',
    'update.available': '更新あり — {version}',
    'update.apply': '再起動して更新する',
    'update.check': '更新を確認する',
    'update.checking': '確認しています…',
    'update.none': 'いまが最新です（{version}）。',
    'update.failed': '確認できませんでした（{why}）。',
    'update.notes': '何が変わったか',
    'update.notes.none': '書かれていません。',
    'update.downloading': '落としています… {percent}%',
    'update.installed': '入れ替えました。立て直すと新しいほうになります。',
    'update.later': 'あとで',
    'revoke.irreversible': 'この失効は取り消せません。',
    'revoke.confirm': '{device} を失効させる',
    'door.refused': '断りました。',
    'link.direct': '直接',
    'link.relayed': '中継',
    'link.unknown': '不明',
    'roster.capacity': '{current} / {capacity}',
    'roster.title': 'このルームに入っている人',
    'roster.groups': '組（@ で呼べる）',
    'tile.me': '自分',
    'tile.me.cameraOff': 'カメラは切ってあります。下の［カメラ］で映ります',
    'tile.me.agentVoice': 'エージェントの声',
    'tile.peer': '相手',
    'tile.peer.noVideo': '映像はまだ届いていません',
    'tile.agent': 'エージェント（映像はありません）',
    'meeting.start.title': 'ルームをつくる',
    'meeting.key.label': 'ルームキー',
    'meeting.key.count': '{n} 本出しました',
    'meeting.key.each': '1 本につき 1 人です。呼ぶ人ごとに、別のルームキーを渡してください。',
    'meeting.key.nth': '{n} 本目',
    'key.hand': 'この人にルームキーを渡す',
    'key.hand.title': '{name} に渡す 1 本',
    'key.hand.hint': 'これは {name} ぶんの 1 本です。1 本につき 1 人しか入れません。リンクか QR、またはルームキーの文字を、別の手段（対面・電話・ほかのチャット）で渡してください。',
    'key.hand.for': '{name} へ渡した',
    'key.hand.again': 'この人にはもう 1 本渡してあります。渡し損じたときは、もう 1 本出せます（前の 1 本も生きています）。',
    'meeting.key.howmany': '何人ぶん',
    'meeting.key.hint': 'これを入ってほしい人に渡します。渡した相手だけが入れます。24 時間で切れます。紙に書いても、読み上げても渡せます。',
    'meeting.start.action': 'ルームをつくる',
    'meeting.join.title': 'もらったルームキーでルームに入る',
    'meeting.join.hint': 'もらった側が入ります。渡した側は待つだけです。',
    'meeting.join.action': 'ルームに入る',
    'meeting.key.own': 'これは自分のルームキーです。入ってほしい人に渡してください。',
    'meeting.key.expired': 'このルームキーは期限が切れています。新しいものをもらってください。',
    'meeting.key.tooearly': 'このルームキーは、まだ始まっていません。',
    'link.closed': '相手が退出しました。',
    'link.screenless': '相手は画面なしで入っています（文字だけ）。映像と音は使えません。',
    'link.lost':
      '相手との経路が切れました。同じルームキーで戻ってこられます — 待っています。' +
      '（届かないときは、この機械の番地が変わっています — ルームキーを出し直してください）',
    'link.lost.host':
      '主催との経路が切れました。主催が立ち上げ直したら、［前のルームに戻る］で入り直せます（ルームキーはもらい直さなくて構いません）。',
    'link.blocked.copy': '直し方をコピー（管理者の PowerShell に貼ります）',
    'link.blocked.copied': 'コピーしました',
    'link.blocked.notit': '経路が付きません。この PC の通信の許可はあるので、ふさがりが原因ではなさそうです。相手の側か、網の途中かもしれません。',
    'link.blocked.unknown': '経路が付きません。この PC の通信の許可を調べられませんでした（{why}）。許可の有無は分かっていないので、足す前に相手の側も見てください。',
    'link.relay.missing':
      '相手へ映像と音を届けられていません。割符の画面を立ち上げ直してください（文字のやりとりはそのまま届いています）。直らなければ、記録（warifu.log）の「映像の道」の行を知らせてください。',
    'link.blocked':
      'この PC から相手へ経路が付きません。ファイアウォールが割符の画面の通信を止めていることがあります（文字は届くのに映像だけ乗らない、という形で出ます）。Windows では、初めて開くときに管理者が通信の許可を足す必要があります。',
    'browser.only': 'ブラウザで開いています。ルームは warifu の窓でだけ動きます。',
    'camera.denied': 'カメラとマイクが許可されていません。OS の設定で許可してください。',
    'camera.missing': 'カメラかマイクが見つかりません。',
    'camera.busy': 'ほかのアプリがカメラを使っています。',
    'meeting.key.copy': 'ルームキーをコピー',
    'meeting.key.copied': 'コピーしました',
    'meeting.key.reveal': 'ルームキーの全文を見る',
    'meeting.key.more': 'ルームキーをもう 1 本出す',
    'meeting.key.more.hint': '1 本のルームキーで入れるのは 1 人だけです。もう 1 人入れるなら、もう 1 本出してその人に渡します。前のルームキーは使えたままです。',
    'roster.name.action': '名前を付ける',
    'roster.host': '主催',
    'chat.agentOf': '{name} のエージェント',
    'chat.chart.table': '表で見る',
    'chat.chart.cannot': 'グラフにできません：{why}',
    'chat.link.qr': 'QR',
    'chat.link.qr.title': 'QR コードで出す（スマホで開く）',
    'chat.link.qr.hint': 'スマホのカメラで読むと、この URL が開きます',
    'chat.link.qr.close': '閉じる',
    'mail.readStanding.label': 'エージェントにメールを読ませる（取り消すまで・要点と本文）',
    'mail.readStanding.hint': 'この PC のエージェントは、届いたメールの要点と本文を、毎回聞かずに読めます。送るのは今までどおりあなたが確かめます。外すと、また読むたびに聞きます。',
    'away.approve.label': 'この PC を離れているときは、Claude Code の確認で通す',
    'away.approve.hint': 'Claude Code が出す許可の確認で、あなたが許したものだけ通ります。Claude Code の側で割符の道具を「いつも許可」にはしないでください。メールの送信だけは、Claude Code に出る問い合わせで全文を見て選んだときに出ます（道具を「いつも許可」にしていても、ここで止まります）。',
    'pass.allow.untilRevoked': '取り消すまで聞かない',
    'pass.allowed.untilRevoked': '通しました。{who} は{what}を、取り消すまで聞かれずに使えます（［メール］か下の一覧で取り消せます）。',
    'mail.terminal.label': '端末の許可で送る（画面の［送る］を待たない）',
    'mail.terminal.hint': 'エージェントの道具（Claude Code など）が許可を求めるときに出す全文を見て許してください。その道具で mail_send を「いつも許す」にしないでください。',
    'chat.personAt': '{name} の中の人',
    'chat.copy': '本文をコピー',
    'roster.kick': '外す',
    'roster.kicked': '{who} をこのルームから外しました',
    'roster.kick.sure': 'このルームから外しますか（戻れなくなります）',
    'roster.kick.yes': '外す',
    'roster.kick.no': 'やめる',
    'mail.send.ask': 'エージェントがメールを送ってよいか聞いています',
    'mail.send.askReply': 'エージェントが返信を送ってよいか聞いています',
    'mail.send.who': '{who} が {from} から送ろうとしています。全文を読んでから押してください',
    'mail.send.to': '宛先',
    'mail.send.subject': '件名',
    'mail.send.body': '本文（矢印キーで送って読めます）',
    'mail.send.attachments': '添付',
    'mail.send.go': '送る',
    'mail.send.keep': '送らない',
    'pass.action.mail.send': 'メールの送信',
    'pass.action.file.send': 'ファイルの送信',
    'pass.action.file.save': '届いたファイルの保存',
    'pass.action.room.kick': 'ルームから人を外す',
    'agent.cursor.tag': 'エージェント',
    'agent.cursor.close': '閉じる',
    'agent.cursor.notFound': '「{target}」が画面に見つかりません',
    'agent.cursor.handsOff': '「{target}」は人が押すものなので、押しませんでした',
    'agent.cursor.done.point': '「{target}」を指しました',
    'agent.cursor.done.click': '「{target}」を押しました',
    'agent.cursor.done.type': '「{target}」に打ちました',
    'agent.cursor.done.say': '一言を出しました',
    'pass.action.screen.act': '画面のカーソル操作',
    'chat.copied': 'コピーしました',
    'chat.reply': '返信',
    'chat.reply.to': '{name} への返信',
    'chat.reply.cancel': '返信をやめる',
    'chat.reply.gone': '前の発言への返信（この画面には残っていません）',
    'chat.reply.image': '［画像］',
    'chat.reply.jump': '元の発言へ移る',
    'roster.name.save': '決める',
    'roster.name.placeholder': '呼び名（例: Mac Air のエージェント）',
    'meeting.status.waiting': '相手を待っています',
    'meeting.status.none': 'まだルームに入っていません',
    'meeting.status.live': 'つながっています',
    'meeting.end': '会議を終える（チャットに戻る）',
    'rail.status.live': '接続中',
    'rail.status.waiting': '待機中',
    'meeting.status.recvonly':
      'つながっています（相手の映像を受けています。あなたは送っていません —— ［映像と音を足す］を押すと送ります）',
    'meeting.status.sendonly':
      'つながっています（あなたは送っています。相手の映像は来ていません）',
    'meeting.status.both': 'つながっています（映像と音を、送って受けています）',
    'meeting.status.textonly': 'つながっています（いま文字だけです。カメラもマイクも使っていません）',
    'meeting.status.hostLost': '主催と切れています（ほかの機械とはつながっています）。主催ごしの発言は、戻るまで届きません',
    'meeting.status.holding': 'つながっています（カメラとマイクは点いていますが、相手へは何も送っていません）',
    'setup.mic.none': 'マイクが見つかりません',
    'setup.camera.none': 'カメラが見つかりません',
    'edit.cut': '切り取る',
    'edit.copy': 'コピー',
    'edit.paste': '貼り付け',
    'edit.selectAll': 'すべてを選択',
    'edit.pasteHint': '貼り付けは ⌘V を使ってください。',
    'setup.mode.both': '映像と音声を送ります',
    'setup.mode.audio': 'カメラが無いので、音声だけ送ります',
    'setup.mode.none': 'カメラもマイクも無いので、受け取るだけで入ります',
    'meeting.join.working': '入っています…',
    'chat.title': '文字で話す',
    'chat.hint': '同じルームに入っている人へ届きます。残りません — 閉じると消えます。',
    'chat.placeholder': '書いて Enter（改行は Shift+Enter）',
    'pane.divider': '仕切り（左右にドラッグで幅を変える・ダブルクリックで元の幅）',
    'chat.file.attach': 'ファイルを送る（1 本 10 MB まで。相手が［保存］を押したときだけ、相手の PC に置かれます）',
    'chat.file.nobody': 'まだ誰も入っていないので、ファイルは送れません',
    'chat.file.sent': '送りました（{n} 台へ・指紋 {fp}）',
    'chat.file.save': '保存',
    'chat.file.saved': 'Downloads に置きました：{path}',
    'chat.file.fingerprint': '指紋 {fp}',
    'chat.file.exec': '実行できるファイルです。開く前に、送った人に確かめてください',
    'chat.file.outsiders': '連絡先に無い人にも届きます（{names}）。それでも送りますか',
    'chat.file.outsiders.send': 'それでも送る',
    'chat.file.outsiders.cancel': 'やめる',
    'chat.file.check': '送った人に「指紋は {fp} で合っていますか」と聞き返せます',
    'chat.image.attach': '画像を添える（何枚でも。貼り付けでも添えられます。［送る］で文字と一緒に送ります。ドラッグした画像はすぐ送ります。大きい画像は縮めて送ります）',
    'chat.image.attached': '添えた画像',
    'chat.image.remove': 'この画像を外す',
    'chat.image.alt': '{who} が送った画像',
    'chat.image.close': '閉じる',
    'chat.image.save': 'ダウンロードに保存',
    'chat.image.saved': '保存しました: {path}',
    'chat.image.saveFailed': '保存できませんでした: {why}',
    'chat.image.notKept': '［画像がありました。立ち上げ直す前のものなので、見られません］',
    'chat.history.unreadable': '前の会話を開けませんでした。この機械で残したものではないようです（脇へ退けて、空から始めます）',
    'chat.image.nobody': '画像はルームの相手に届きます。いまはほかの機械の人がいません。',
    'chat.send': '送る',
    'chat.secret.found': '秘密らしいもの（{what}）が入っています。送ると取り消せません',
    'chat.secret.hint': '割符の会話は、届いた各機械に写しが残ります。その部分を消してから送るか、確かめたうえで送ってください。',
    'chat.secret.send': 'それでも送る',
    'chat.secret.cancel': '送らずに直す',
    'chat.confirm.ask': 'この文を送りますか。送ると取り消せません。',
    'chat.confirm.masked': '強い言葉を ＊ で伏せました。伏せた文で送りますか。',
    'chat.confirm.send': '送る',
    'chat.confirm.sendMasked': '伏せて送る',
    'chat.confirm.cancel': 'やめて直す',
    'edit.confirmSend': '送る前に毎回確かめる',
    'edit.maskAbuse': '強い言葉を ＊ で伏せる',
    'room.look.icon': 'アイコン',
    'room.look.color': '色',
    'room.look.reset': 'アイコン・色・番号を元に戻す',
    'room.look.change': 'アイコン・色・番号を変える',
    'room.look.number': '番号',
    'room.look.number.hint': '例：3',
    'room.look.shared': 'ルームの全員に、同じ印で見えます。',
    'room.look.color.none': '色なし',
    'room.look.color.brown': '茶',
    'room.look.color.green': '緑',
    'room.look.color.yellow': '黄',
    'room.look.color.red': '赤',
    'room.look.color.blue': '青',
    'room.look.color.gray': '灰',
    'chat.secret.kind.hex': '長い 16 進の並び',
    'chat.secret.kind.assign': '「TOKEN=」のような名前と値',
    'chat.secret.kind.apikey': 'API キーの形',
    'chat.secret.kind.pem': 'プライベートキー（SSH など）',
    'chat.secret.kind.roomkey': 'ルームキーの全文',
    'chat.empty': 'まだ何もありません',
    'chat.joined': '{who} が入りました',
    'chat.left': '{who} が退室しました',
    'chat.lost': '{who} との経路が切れました',
    'chat.nobody': 'ルームにはまだ誰も入っていません。ルームキーを渡して、入ってもらうと送れます。',
    'chat.agent': 'マイ PC エージェント',
    'chat.desk': 'この PC のエージェントがつながっています。ルームに人が入っていなくても話しかけられます。',
    'chat.placeholder.desk': 'マイ PC エージェントに話しかける（改行は Shift+Enter）',
    'chat.late': '留守中',
    'chat.tod.late': '深夜',
    'chat.tod.morning': '朝',
    'chat.tod.day': '昼',
    'chat.tod.evening': '夕方',
    'chat.tod.night': '夜',
    'secret.title': '預け物',
    'secret.here': 'このルーム',
    'secret.mine': '自分が預けたもの',
    'secret.empty': 'このルームに、あなたが見られる預け物はありません。',
    'secret.mineEmpty': 'まだ預けたものはありません。',
    'secret.add': '預ける',
    'secret.add.title': '新しく預ける',
    'secret.name': '名前',
    'secret.name.hint': '例：shop-develop/admin（空白なし）',
    'secret.purpose': '何のための値か（1 行）',
    'secret.value': '値（パスワード・API キーなど）',
    'secret.to': '宛先',
    'secret.to.hint': '見られるのは預けた人と宛先だけ。エージェントは取り出すたびに頼み、人が押します。',
    'secret.seat': 'エージェント',
    'secret.other': '別の PC',
    'secret.save': 'この内容で預ける',
    'secret.cancel': 'やめる',
    'secret.show': '見る',
    'secret.hide': '隠す',
    'secret.copy': '写す',
    'secret.copied': '写しました',
    'secret.log': '記録',
    'secret.log.empty': 'まだ誰も見ていません。',
    'secret.log.saw': '{when} {who} が見た',
    'secret.log.took': '{when} {who} が取り出した（{pressed} が押した）',
    'secret.log.refused': '{when} {who} の頼みを {pressed} が断った',
    'secret.log.other': '{when} {who}：{what}',
    'secret.edit': '直す',
    'secret.edit.value': '新しい値（変えないなら空のまま）',
    'secret.edit.save': '直す',
    'secret.revoke': '取り消す',
    'secret.revoke.confirm': '本当に取り消す',
    'secret.from': '{who} から {to} へ',
    'secret.when': '預けた日 {date}',
    'secret.room': 'ルーム {room}',
    'secret.ask': '{who} が預け物を取り出したいと言っています',
    'secret.ask.what': '「{name}」（{purpose}）・ルーム {room}',
    'secret.ask.hint': '渡すのはこの 1 回だけ。値はそのエージェントにだけ渡り、会話には流れません。',
    'secret.ask.give': '渡す',
    'secret.ask.keep': '渡さない',
    'secret.bad.name': '名前は 1〜64 字で、空白を入れずに書いてください。',
    'secret.bad.purpose': '何のための値かを 1 行（200 字まで）で書いてください。',
    'secret.bad.value': '値は 1〜4096 字で、改行を入れずに入れてください。',
    'secret.bad.to': '宛先を 1 人以上選んでください。',
    'secret.old': 'この PC の割符が古いので渡せません',
    'secret.ask.from': '{pc} の PC から',
    'chat.more': 'もっと見る',
    'chat.earlier': '前の {n} 件を読む',
    'chat.less': 'たたむ',
    'chat.mention.to': '{who} を呼びます（ルームの全員に見えます）',
    'chat.mention.me': 'あなた宛て',
    'chat.mention.line': '宛て',
    'chat.mention.all': '全員',
    'chat.mention.cc': 'cc',
    'chat.mention.ccTo': '{who} に写しを送ります（起こしません・返事は要りません。ルームの全員に見えます）',
    'chat.mention.missing': '{who} に当たる相手が、このルームに見当たりません。送りましたが、誰も呼ばれていません',
    'chat.mention.near': '近い名前: {names}',
    'chat.mention.ccMe': '写し',
    'chat.ack.press': '受けました',
    'chat.ack.by': '{who} が受けた',
    'chat.ack.waiting': 'まだ受けていない（{n} 分）',
    'chat.ack.waiting.who': '{who} がまだ受けていない（{n} 分）。送り直すか、人に知らせてください',
    'chat.ack.how': '押した・返事を書いた・エージェントが読んだ、のどれかで返ります。画面に出ただけでは返りません（既読ではありません）',
    'chat.react.add': '反応を付ける',
    'chat.view.tags.n': 'タグ（{n}）',
    'chat.image.prev': '前の画像（←）',
    'chat.image.next': '次の画像（→）',
    'chat.image.count': '{n} / {total}',
    'chat.view.label': '絞り込み',
    'chat.view.toMe': '自分宛て',
    'chat.view.toMe.title': '自分を @ で呼んだ発言・@all・自分の発言への返信だけを出す',
    'chat.view.unread': '自分宛てで、まだ開いていない発言: {n} 件',
    'chat.view.tags': 'タグ',
    'chat.view.tag.title': 'このタグの発言だけを出す（もう一度押すと戻す）',
    'chat.view.hashtag.title': '押すと、このタグの発言だけを出す（会話ぜんぶから探す）',
    'chat.view.size': '文字',
    'chat.view.size.s': '小',
    'chat.view.size.m': '中',
    'chat.view.size.l': '大',
    'chat.view.size.xl': '特大',
    'chat.view.size.title': '文字の大きさ（この機械で覚えます）',
    'chat.view.none': '絞った条件に合う発言はありません',
    'chat.view.clear': '絞りを外す',
    'chat.react.who': '{who} が付けました',
    'chat.react.mine': '{who} が付けました。押すと外します',
    'chat.react.thanks': 'ありがとうございます',
    'chat.react.ok': '承知しました',
    'chat.react.okay': 'OKです',
    'chat.react.will_check': '確認します',
    'chat.react.on_it': '取り掛かります',
    'chat.react.done': '済みました',
    'chat.react.wait': '少し待ってください',
    'chat.mention.pick': '呼ぶ相手を選ぶ（↑↓ で選び、Enter で入れる）',
    'cli.old': 'この PC の warifu コマンドが古いままです（{ver}）。{path} を消してから、新しいものを置いてください（上書きすると、起動しなくなることがあります）。画面だけ上げても、コマンドは上がりません。',
    'cli.ahead': 'この PC の warifu コマンド（{ver}）のほうが新しいです。画面を上げてください。{path}',
    'cli.oldReplaceable': 'この PC の warifu コマンドが古いままです（{ver}・{path}）。画面と同じ版に入れ替えられます。',
    'cli.bundleStale': '画面の中の warifu コマンドが古いまま残っています（{ver}・{path}）。更新のとき、エージェントが使っていて書き換えられませんでした。エージェントをすべて閉じてから、この版をもう一度入れてください。そのあと warifu setup を 1 回打つと、エージェントは画面の外に写したコマンドを使うようになり、次からは止まりません。',
    'cli.replace': 'コマンドも上げる',
    'cli.replaced': 'warifu コマンドを {ver} に入れ替えました（{path}）。動いているエージェントは、立ち上げ直すと新しいコマンドで動きます。',
    'cli.replaceFailed': 'warifu コマンドを入れ替えられませんでした: {why}',
    'chat.new': '新しい発言 {n} 件',
    'chat.new.title': 'いちばん下まで送ります',
    'send.absent': 'いま届きません。留守中の受け取りを設定すると、留守でも届きます。',
    'postbox.title': '留守中の受け取り（任意）',
    'postbox.hint': 'あなたが起動していない間、届いた言葉を封のまま預かってもらう所です。中身は預かる側にも読めません。設定しなければ、あなたが起動している間だけ届きます。',
    'postbox.placeholder': '預かってもらう相手の宛先を貼り付ける',
    'postbox.save': '設定する',
    'postbox.clear': '外す',
    'postbox.saved': '留守中の受け取りを設定しました。',
    'postbox.cleared': '留守中の受け取りを外しました。',
    'postbox.kept': 'いま相手に届かないので、相手の受け取り先へ預けました。相手が起動したときに届きます。',
    'mark.sent': '送信済み',
    'mark.sent.hint': '相手の機械まで届きました。読んだかどうかは分かりません（既読を集める機械が無いためです）。',
    'mark.kept': '受信待ち',
    'mark.kept.hint': '相手が受け取れるようになったら届きます。それまでは受け取り先が封のまま預かっています。',
    'mark.none': '送れていません',
    'mark.none.hint': '経路も受け取り先も無いので、どこにも残っていません。',
    'postbox.received': '留守中に届いていた分が {n} 通ありました。',
    'pane.contacts': '連絡帳',
    'pane.meeting': 'ルーム',
    'pane.schedule': '予定',
    'pane.logins': 'パスワード',
    'pane.logins.hint': 'パスワード帳：ID とパスワードをしまい、［渡す］で人やエージェントへ渡す（ルームの預け物の代わり）',
    'logins.title': 'パスワード',
    'logins.empty': 'ID とパスワードをしまっておけます。しまったものは、人やエージェントに渡せます。',
    'logins.add': '＋ 追加',
    'logins.add.title': 'パスワードをしまう',
    'logins.edit.title': '直す',
    'logins.field.title': '名前',
    'logins.field.title.hint': '例：お名前.com',
    'logins.field.username': 'ID',
    'logins.field.password': 'パスワード',
    'logins.field.password.keep': '変えないときは空のまま',
    'logins.field.url': 'URL（なくてもよい）',
    'logins.save': '保存',
    'logins.cancel': 'やめる',
    'logins.copy': '写す',
    'logins.copied': 'パスワードを写しました（30 秒で消えます）',
    'logins.give': '渡す',
    'logins.more': 'ほかの操作',
    'logins.menu.edit': '直す',
    'logins.menu.remove': '消す',
    'logins.menu.log': '記録',
    'logins.menu.noAsk': 'このエージェントには毎回聞かずに渡す',
    'logins.menu.noAgents': 'この PC につながっているエージェントはいません',
    'logins.remove.confirm': '『{name}』を消しますか。この PC のパスワード帳から消えます。元に戻せません。',
    'logins.remove.go': '消す',
    'logins.for': '{who} 用',
    'logins.noAskTag': '聞かずに渡す：{who}',
    'logins.bad.title': '名前を入れてください',
    'logins.bad.password': 'パスワードを入れてください',
    'logins.bad.line': '名前・ID・URL に改行は入れられません',
    'logins.bad.long': '長すぎます（1 つの項目は 1200 字まで）',
    'logins.give.title': '『{name}』を誰に渡しますか',
    'logins.give.go': '渡す',
    'logins.give.hint': '名前を押すと渡します。受け取るかは相手が決めます。',
    'logins.give.none': '渡せる相手がいません。相手と同じルームに入るか、連絡帳で相手を覚えると、ここに出ます。ルームへは、相手からもらったルームキーを貼って入ります。',
    'logins.give.agent': 'エージェント',
    'logins.give.thisPc': 'この PC',
    'logins.give.offline': 'いまつながっていません',
    'logins.give.sent': '{who}に渡しました。受け取るかは相手が決めます',
    'logins.give.sentAgent': '{who}（エージェント）が使えるようにしました',
    'logins.give.queued': '{who}さんは今つながっていません。つながったら届きます',
    'logins.offer.title': '{who}さんから『{name}』（ID: {id}）が届きました',
    'logins.offer.forAgent': '{agent}（エージェント）宛て',
    'logins.offer.forAgentBare': '{agent}宛て',
    'logins.offer.hint': '受け取ると、この PC のパスワード帳に入ります。パスワードはここには出しません。',
    'logins.offer.accept': '受け取る',
    'logins.offer.decline': '受け取らない',
    'logins.use.title': '{agent}（エージェント）が『{name}』を使いたいと言っています',
    'logins.use.titleBare': '{agent}が『{name}』を使いたいと言っています',
    'logins.use.why': '訳',
    'logins.use.id': 'ID: {id}',
    'logins.use.hint': '渡すと、このエージェントにこの 1 回だけ ID とパスワードが渡ります。記録に残ります。',
    'logins.use.give': '渡す',
    'logins.use.keep': '渡さない',
    'logins.use.always': 'このエージェントにはずっと渡す',
    'logins.use.alwaysHint': '［ずっと渡す］にすると、次からこのエージェントには押さずに渡ります（記録には残ります）。あとから［パスワード］の画面で外せます。',
    'logins.noAskOff': '{who} に聞かずに渡すのをやめる（次から毎回聞く）',
    'logins.notice.accepted': '{who}さんが『{name}』を受け取りました',
    'logins.notice.declined': '{who}さんは『{name}』を受け取りませんでした',
    'logins.log.title': '『{name}』の記録',
    'logins.log.empty': 'まだ記録はありません',
    'logins.log.pressed': '押した人：{who}',
    'logins.log.saved': '{who} がしまった',
    'logins.log.edited': '{who} が直した',
    'logins.log.copied': '{who} が写した',
    'logins.log.gave': '{who} に渡した',
    'logins.log.accepted': '{who} から受け取った',
    'logins.log.wasAccepted': '{who} が受け取った',
    'logins.log.wasDeclined': '{who} は受け取らなかった',
    'logins.log.gaveNoAsk': '{who} に聞かずに渡した',
    'logins.log.refused': '{who} に渡さなかった',
    'logins.log.noAskOn': '{who} には毎回聞かずに渡すことにした',
    'logins.log.noAskOff': '{who} にも毎回聞くことにした',
    'logins.log.other': '{what}（{who}）',
    'logins.close': '閉じる',
    'mail.accounts.title': 'いまのアドレス',
    'mail.all': 'すべての受信箱',
    'mail.sent': '送信済み',
    'mail.sent.all': 'すべての送信済み',
    'mail.sent.empty': '送信済みに通がありません。',
    'mail.sent.pick': '左の一覧から 1 通選ぶと、送った本文を文字だけで出します。',
    'mail.sent.readonly': '読むだけです。送信済みの箱は何も書き換えません。',
    'mail.sent.to': '宛先: {to}',
    'mail.sent.more': 'ほか {n}',
    'mail.sent.noTo': '（宛先なし）',
    'mail.sent.failed': '送信済みを読めなかった口: {list}',
    'mail.sent.from': '送った口: {address}',
    'mail.addresses': 'アドレス',
    'mail.manage': 'アドレスとコネクタ',
    'mail.back': '受信箱へ戻る',
    'mail.counts': '{n} のアドレス・未読 {unread}',
    'mail.dot': '{address} 宛て',
    'mail.agentReads.on': 'エージェントが読める（取り消すまで）',
    'mail.agentReads.off': 'エージェントは読むたびに聞く',
    'mail.secretMissing': 'パスワードや API キーがまだ入っていないアドレスがあります。',
    'mail.soon': 'これから',
    'mail.soon.title': 'これから足すもの',
    'mail.soon.p2p': 'P2P のアドレス',
    'mail.soon.p2p.desc': '割符の機械どうしで直接届くメール。まだ使えません。',
    'mail.soon.connector': 'ふつうのメールへ出す口',
    'mail.soon.connector.desc': 'P2P のアドレスとふつうのメールを行き来させます。送るときは、あなたのアドレスの SMTP を使います。まだ使えません。',
    'mail.accounts.none': '控えた口はありません。下の［口を足す］で足すか、エージェントに mail_account_add で控えてもらいます（ターミナルなら warifu mail add <アドレス>）。',
    'mail.kind.gmail': 'Gmail（読む・送る）',
    'mail.kind.imap': 'IMAP（読む・送る）',
    'mail.kind.resend': 'Resend（送るだけ）',
    'mail.secret.ok': '秘密: 入っている',
    'mail.secret.missing': '秘密: まだ',
    'mail.secret.enter': '秘密を入れる',
    'mail.secret.redo': '入れ直す',
    'mail.secret.save': 'キーチェーンに置く',
    'mail.secret.save.windows': '資格情報マネージャーに置く',
    'mail.secret.save.other': '秘密の置き場に置く',
    'mail.send.from': '差出人',
    'mail.send.via': '{from} の口から送ります',
    'mail.senders.title': '送れる差出人',
    'mail.senders.hint': 'Gmail で送信元として承認した別名だけを足してください。承認していない別名で送ると、Gmail がこの口のアドレスに書き換えます。エージェントは選べますが、足せるのは人だけです。',
    'mail.senders.add': '足す',
    'mail.senders.placeholder': '別名のアドレス',
    'mail.senders.remove': '{who} を外す',
    'mail.secret.cancel': 'やめる',
    'mail.secret.hint.password': 'アプリパスワード（Gmail は 16 字）を打ってください。字は割符の記録にも、エージェントにも渡らず、この PC の秘密の置き場（macOS はキーチェーン・Windows は資格情報マネージャー）にだけ置かれます。',
    'mail.secret.hint.apikey': 'Resend の API キー（re_ で始まる字）を打ってください。字は割符の記録にも、エージェントにも渡らず、この PC の秘密の置き場（macOS はキーチェーン・Windows は資格情報マネージャー）にだけ置かれます。',
    'mail.add.open': '口を足す',
    'mail.add.title': '新しい口を足す',
    'mail.add.address': 'アドレス',
    'mail.add.kind': '種類',
    'mail.add.host': 'IMAP のホスト',
    'mail.add.port': 'ポート',
    'mail.add.notify': '新しい通の知らせ方',
    'mail.add.notify.important': '大事なものだけ（受注・問い合わせ・請求・未分類・なりすまし疑い）',
    'mail.add.notify.all': 'すべて',
    'mail.add.notify.none': '知らせない（見張らない）',
    'mail.add.secret': '秘密（パスワード・API キー）',
    'mail.add.secret.later': '空のまま足して、あとで［秘密を入れる］で入れることもできます。',
    'mail.add.mailboxes': '読む箱',
    'mail.add.mailboxes.hint': 'inbox（既定・受信箱だけ）／all（Gmail はすべてのメール。ほかはごみ箱・迷惑・送信済み・下書きを除く全部）／ラベルかフォルダの名前を「,」で区切って。Gmail のフィルタで受信トレイをスキップした通は、受信箱だけでは見えません。',
    'mail.add.mailboxes.chip': '読む箱: {boxes}',
    'mail.where': '在りか: {where}',
    'mail.add.submit': 'この口を足す',
    'mail.secret.saved': '置きました',
    'pass.action.mail.account': 'メールの口を控える・外す',
    'pane.mail': 'メール',
    'mail.title': '受信箱',
    'mail.readonly': '読むだけです。開いても既読にしません。ここから送ることはできません。',
    'mail.reload': '読み直す',
    'mail.loading': '受信箱を読んでいます…',
    'mail.none': 'メールのアドレスを控えていません。ターミナルで warifu mail add <アドレス> を打つと、読むだけでつなぎます。',
    'mail.failed': '読めなかった受信箱があります: {list}',
    'mail.empty': '受信箱に通がありません。',
    'mail.pick': '左の一覧から 1 通選ぶと、本文を文字だけで出します（既読にはしません）。',
    'mail.opening': '開いています…',
    'mail.images': '外の画像 {n} 枚は読み込んでいません。',
    'mail.attachments': '添付: {names}',
    'mail.noSubject': '（件名なし）',
    'mail.noRule': 'どの規則にも当たりませんでした。',
    'mail.why.title': 'なぜこの仕分けか',
    'mail.rule.open': 'この送り元の規則を作る',
    'mail.rule.title': 'この送り元の規則',
    'mail.rule.lead': 'この送り元の通から、決めた項目だけをエージェントが読めるようにします（本文は渡しません）。作るのも外すのも、この画面の人だけです。',
    'mail.rule.kind': '種類（英小文字・数字・点。例: invoice）',
    'mail.rule.markers': '目印（1 行に 1 つ。すべて本文にある通にだけ当たります。空でもかまいません）',
    'mail.rule.extracts': '抜く項目（1 行に 1 つ「名前 = この語の後ろ」。行末まで取ります）',
    'mail.rule.priority': '優先度',
    'mail.rule.priority.Low': '低い',
    'mail.rule.priority.Normal': 'ふつう',
    'mail.rule.priority.High': '高い',
    'mail.rule.action': '人の判断が要る',
    'mail.rule.preview': 'この通で試すと',
    'mail.rule.preview.miss': '目印がこの通に無いので、この通には当たりません',
    'mail.rule.preview.empty': '（見つかりません）',
    'mail.rule.approve': '承認する',
    'mail.rule.cancel': 'やめる',
    'mail.rule.existing': 'この送り元で承認済みの規則（上から順に当たります）',
    'mail.rule.none': 'この送り元の規則はまだありません',
    'mail.rule.remove': '外す',
    'mail.rule.row': '{kind}・目印 {markers}・抜く {fields}',
    'mail.rule.saved': '承認しました。エージェントは次の呼びから、この規則で読めます',
    'mail.rule.removed': '外しました',
    'mail.rule.err.kind': '種類は英小文字・数字・点で書いてください（例: invoice）',
    'mail.rule.err.extract': '抜く項目は「名前 = この語の後ろ」の形で、両方を書いてください',
    'mail.rule.err.noExtract': '抜く項目を 1 つ以上書いてください（無いと、エージェントは何も読めません）',
    'mail.rule.err.control': '目印や項目に、タブは入れられません',
    'mail.why.machine': '機械の判定（ヘッダだけ）',
    'mail.why.agent': '{who} の判定（本文まで読んだ・{at}）',
    'mail.why.differs': '機械と違う',
    'mail.tag.spoof': 'なりすまし疑い',
    'mail.tag.spam': '迷惑',
    'mail.tag.billing': '請求',
    'mail.tag.order': '受注',
    'mail.tag.inquiry': '問い合わせ',
    'mail.tag.notice': '知らせ',
    'mail.tag.ad': '広告',
    'mail.tag.unsorted': '未分類',
    'contacts.this': 'この PC',
    'contacts.me': 'あなた',
    'contacts.me.row': 'あなた（この PC の人）',
    'contacts.noname': '名無しさん',
    'contacts.unread': 'まだ読んでいない発言 {n} 件',
    'contacts.desk': 'マイ PC エージェント',
    'contacts.desk.none': 'このエージェントは、いま繋がっていません。',
    'contacts.saved': '連絡先',
    'contacts.late': '留守中に届いた相手',
    'contacts.claimed': '本人は「{name}」と名乗っています。',
    'contacts.where': '話しかけるときは、会話の欄に打ちます。',
    'contacts.rooms': 'ルーム',
    'room.members.some': '人が入っています。',
    'room.alone': 'まだ自分だけです。ルームキーを渡すと入ってもらえます。',
    'room.invite': 'このルームに人を呼ぶ',
    'room.invite.title': 'このルームに渡す 1 本',
    'room.invite.hint': 'この 1 本で 1 人が入れます。リンクか QR、またはルームキーの文字を、呼びたい相手に渡してください。もう 1 人呼ぶなら、もう 1 本出します。',
    'room.host': 'あなたが作ったルームです',
    'contacts.empty': 'まだ誰も覚えていません。ルームで会った相手に呼び名を付けると、ここに残ります。',
    'contacts.pick': '相手を選ぶと、できることが出ます。',
    'home.title': 'できること',
    'home.lead': '相手を選ぶと、その相手にできることが出ます。左の一覧から選んでください。',
    'home.now': 'いまの様子',
    'home.seats': 'この PC のエージェント',
    'home.rooms': 'ルーム',
    'home.people': '{n} 人',
    'home.rooms.n': '{n} 室（{m} 人）',
    'home.contacts': '連絡先',
    'home.postbox': '留守中の受け取り',
    'home.postbox.on': '設定済み',
    'home.version': 'いまの版',
    'home.postbox.off': '未設定',
    'home.chat': '相手を選ぶと、その人とだけの会話になります。',
    'home.group': 'この相手にルームキーを渡します。1 本につき 1 人です。押すと、ルームキーを出す所へ移ります。',
    'home.call': '覚えている住所へ直接つなぎます。同じ網なら繋がります。呼ぶだけで、カメラは点きません（映像はルームの中で足します）。',
    'home.calendar': '自分の予定を書いて置けます。相手の予定は見えません（渡るのは空いている枠だけです）。',
    'home.next': 'はじめの一歩',
    'home.next.hint': 'まだ誰もつながっていません。左の「この PC」のあなたの行を押すと、ルームキーの渡し方が出ます。',
    'contacts.key.label': '公開鍵（あなたの ID）',
    'contacts.me.what': 'これがこの PC のあなたです。閉じても同じ人でいられます。',
    'contacts.me.share': 'この公開鍵は、相手に見せて構いません。これだけでは誰も入ってこられません（入るにはルームキーが要ります）。',
    'meeting.link.label': '入ってもらうリンク',
    'meeting.link.copy': 'リンクをコピー',
    'meeting.copy.which': 'ふだんは「リンクをコピー」で渡します。相手が押すだけで入れます。リンクが使えない相手（CLI・紙・リンクを剥がすチャット）には、「ルームキーをコピー」で文字を渡してください。',
    'meeting.link.hint': 'これを相手に送ります。相手が押すと割符が開いて、入るかどうかを尋ねます（勝手には入りません）。相手にも割符が入っている必要があります。',
    'meeting.qr.reveal': 'QR で見せる',
    'meeting.qr.hint': '目の前の相手に読ませるときはこちら。読み取ると同じリンクになります。',
    'pass.asked': 'エージェントが、これを使ってよいか聞いています',
    'pass.asked.hint': '通すと、このエージェントはそれを使えるようになります。あとで取り消せます。',
    'pass.allow': '通す',
    'pass.refuse': '通さない',
    'pass.allowed': '通しました。{who} は{what}を使えるようになりました（あとで取り消せます）。',
    'pass.refused': '通しませんでした。{who} は{what}を使えません。',
    'pass.who': '{who} が{what}を使いたい',
    'pass.dialog.title': 'エージェントが許可を求めています',
    'pass.dialog.why': 'わけ',
    'pass.dialog.allowDay': '許可する（24 時間）',
    'pass.dialog.allowUntilRevoked': '許可する（外すまで）',
    'pass.dialog.once': '今回だけ',
    'pass.dialog.refuse': '断る',
    'pass.dialog.more': 'ほかに {n} 件待っています',
    'away.chip': '離れていても通す：入',
    'away.chip.title': '押すと切ります。切ると、許可とメールの送信は、この画面で押すまで通りません。入っている間、メールは Claude Code に出る問い合わせで全文を見て［送る］を選んだときだけ出ます',
    'pass.allow.standing': '24 時間聞かない',
    'pass.allowed.standing': '通しました。{who} は{what}を 24 時間、聞かれずに使えます（取り消せます）。',
    'pass.standing': '{what}は、あと {hours} 時間は聞かずに通します',
    'pass.revoke': '取り消す',
    'pass.standing.summary': '聞かずに通している動作が {n} つあります（開くと見られて、取り消せます）',
    'pass.standing.hide': 'この行を隠す（任せる動作が変わったら、また出ます）',
    'pass.action.chat.read': '会話の読み取り',
    'pass.action.chat.send': '会話への書き込み',
    'pass.action.chat.export': '会話の書き出し',
    'pass.action.contacts.read': '連絡帳の読み取り',
    'pass.action.contacts.add': '連絡帳への追加',
    'pass.action.contacts.call': '連絡先の呼び出し',
    'pass.action.room.invite': 'ルームキーの発行',
    'pass.action.room.join': 'ルームへの参加',
    'pass.action.room.leave': 'ルームからの退出',
    'pass.action.room.rename': 'ルームの名前と印の変更',
    'pass.action.room.group': 'ルームの組の変更',
    'pass.action.room.describe': 'ルームの使い道の変更',
    'pass.action.room.handoff': 'ルームキーの手渡し',
    'pass.action.screen.read': '画面の読み取り',
    'pass.action.voice.say': '声での読み上げ',
    'pass.action.profile.write': '名乗りの書き換え',
    'pass.action.rules.list': '規則の一覧',
    'pass.action.calendar.freebusy': '予定の空き',
    'pass.action.inbox.list': '受信箱の一覧',
    'pass.action.inbox.open.summary': 'メールの要約',
    'pass.action.inbox.open.structured': 'メールの要点',
    'pass.action.inbox.open.raw': 'メールの本文',
    'pass.action.inbox.open.attachments': 'メールの添付',
    'handoff.asked': 'エージェントが、ルームキーを相手の機械へ渡してよいか聞いています',
    'handoff.who': '{who} が、{to} の機械へ、いま見ているルームのキーを渡そうとしています',
    'handoff.hint': '渡すと、割符の線で相手の機械にだけ届きます（チャットやメールは通りません）。入るかは相手の人が決めます。',
    'handoff.give': '渡す',
    'handoff.keep': '渡さない',
    'handoff.give.always': '今後は聞かずに渡す',
    'pass.standing.untilRevoked': '{what}は、取り消すまで聞かずに通します',
    'link.gift': '{from} からルームキーが届きました。入りますか？',
    'link.gift.hint': '割符の線で、相手の機械から直接届きました。心当たりがなければ入らないでください。',
    'link.gift.declined': '入りませんでした。入るときは、相手にもう一度渡してもらってください。',
    'link.invited': 'リンクでルームに誘われています。入りますか？',
    'link.invited.hint': 'このリンクは誰でも作れます。心当たりのない誘いには入らないでください。',
    'link.invited.enter': '入る',
    'link.invited.no': '入らない',
    'link.gift.always': '今後は聞かずに入る',
    'link.invited.until': 'このルームキーは {until} まで使えます。入らなくても、それまでは使えます。',
    'link.declined': '入りませんでした。このルームキーは {until} まで使えます —— 入るときは、もう一度リンクを開いてください。',
    'contacts.me.key.what': '公開鍵は「あなたが誰か」を表す名前です。これで相手とつながるのではありません。相手の連絡帳に載せてもらうときや、受け取り先の名簿に書いてもらうときに渡します。',
    'howto.title': '知り合いとつながる手順',
    'howto.1': '「ルーム」を開いて［ルームをつくる］を押す',
    'howto.2': '出てきたルームキー（またはリンク）を、相手に渡す',
    'howto.3': '相手が受け取って入ると、つながります',
    'howto.4': 'つながったら呼び名を付ける。次からは連絡帳から呼べます（ルームキーは要りません）',
    'howto.key': 'この手順で渡すのは「ルームキー」です。上の公開鍵ではありません。',
    'contacts.me.copy': '公開鍵（あなたの ID）をコピー',
    'contacts.me.copied': 'コピーしました',
    'contacts.me.address.label': 'この PC の住所',
    'contacts.me.address.copy': '住所をコピー',
    'contacts.me.address.what': '住所はルームキーではありません。これだけでは誰も入れません。お互いの住所を連絡先に足し合うと（エージェントなら contact_add）、ルームキーなしで呼び合えます。',
    'contacts.me.name': 'ここで名乗った名前は、相手の画面にも出ます。ただし相手が呼び名を付けていれば、そちらが優先されます（名乗った名前は誰でも真似できるためです）。',
    'profile.edit': 'プロフィールを書く',
    'profile.name': '名前',
    'profile.bio': '短い紹介',
    'profile.save': '決める',
    'profile.cancel': 'やめる',
    'profile.none': 'まだ書いていません。',
    'profile.ai.who': 'マイ PC エージェント',
    'profile.ai.hint': '名前と紹介は、あなたと、このエージェント自身が書けます。ほかのエージェントは書き換えられません。',
    'profile.face': '顔',
    'profile.face.drop': 'アバター画像に画像をドラッグアンドドロップすると、切り取ってから差し替えられます（PNG・JPG・WebP）。',
    'crop.title': '顔にする所を選ぶ',
    'crop.hint': 'つまんで動かし、大きさを変えられます。丸の中が顔になります。',
    'crop.zoom': '大きさ',
    'crop.apply': 'これにする',
    'profile.face.clear': '初期アバターに戻す',
    'face.big.open': '顔を大きく見る',
    'face.clear.confirm': '初期アバターに戻しますか？',
    'face.clear.confirm.hint': '差し替えた画像は消えます。もう一度落とせば、入れ直せます。',
    'face.clear.do': '戻す',
    'contacts.note': '覚え書き',
    'contacts.note.hint': 'この相手が「どの機械の、何をする人（エージェント）か」を、自分の言葉で書けます。相手には送りません。',
    'contacts.delegate.on': 'この機械からの頼みを任せる（30 日）',
    'contacts.delegate.off': '任せるのをやめる',
    'contacts.delegate.hint':
      '任せると、この相手の機械から直接届いた頼みを、この PC のエージェントがあなたの頼みとして、聞き直さずに進めます。主催ごしに届いた分は任せません。',
    'contacts.delegate.active':
      '任せています（{until} まで）。この相手の機械から直接届いた頼みを、この PC のエージェントはあなたの頼みとして進めます。',
    'room.name': 'ルームの名前',
    'room.nth': 'ルーム {n}（{m} 人）',
    'room.own': 'あなたのルーム',
    'room.of': '{name} のルーム',
    'room.mine': 'あなたが建てた',
    'room.people': 'このルームに入っている（{n}）',
    'room.absent.title': '戻っていない（{n}）',
    'room.absent.minutes': '{n} 分',
    'room.absent.hours': '{n} 時間',
    'room.absent.recall': '呼び戻す',
    'screen.view': '画面を見る',
    'screen.viewTitle': '{name} の画面',
    'screen.waiting': '相手の割符の返事を待っています。相手が古い版なら返事は来ません。',
    'screen.close': '閉じる',
    'screen.refused': '見せてもらえませんでした：{reason}',
    'screen.stopped': '相手が画面を見せるのをやめました。',
    'screen.sharing': '画面を見せています：{name}',
    'screen.stop': '止める',
    'screen.sendFailed': '頼みを送れませんでした：{reason}',
    'screen.noAnswer': '相手の割符が古いか、直接つながっていません。',
    'urgent.title': '急ぎ　{place}を見てください',
    'urgent.task': 'やること',
    'urgent.deadline': '期限',
    'urgent.from': '誰から',
    'urgent.where': '見る場所',
    'urgent.left': 'あと {min} 分（{time} まで）',
    'urgent.over': '期限を過ぎました（{time}）',
    'urgent.seen': '見た・いまやる',
    'urgent.cannot': 'いまは無理',
    'urgent.machine': '{machine} から届きました',
    'screen.control': '操作する',
    'screen.controlling': '操作中',
    'screen.controlAsking': '操作の返事を待っています',
    'screen.controlRefused': '操作させてもらえませんでした：{reason}',
    'screen.controlled': '画面を見せて、操作されています：{name}',
    'screen.controlHint': '絵の上にマウスを置いている間だけ、マウスとキーを相手の機械へ送ります。',
    'screen.lost': '画面が届かなくなりました（相手の割符が止まったか、線が切れました）。',
    'room.absent.hint': '線が切れたまま戻っていません。抜けてはいません。［呼び戻す］で、この機械から呼びに行きます（別の網にいるときは、中継が要ります）。',
    'room.people.host': '主催',
    'room.people.hint': '相手の機械のエージェントは、このルームで話した分だけ出ます。',
    'room.back': '前のルームに戻る',
    'room.back.hint': '前に入ったルームへ入り直します。ルームキーをもう一度もらう必要はありません。ルームキーの期限（24 時間）が切れていても、相手が通してくれるなら戻れます。',
    'room.leave': 'このルームを抜ける',
    'room.manage': 'このルームの設定（名前・エージェント・抜ける）',
    'room.leave.confirm': 'このルームを抜けますか？',
    'room.leave.hint': '抜けたことは、このルームの全員に伝わります。ここの会話は残りません。入り直すには、ルームキーをもう一度もらってください。',
    'room.leave.do': '抜ける',
    'room.name.hint': 'ルームに入っている人みんなに、同じ名前で見えます。誰が付け直しても、新しいものが勝ちます。',
    'room.rule.label': 'このルームのエージェント',
    'room.rule.normal': 'ふつうに話す',
    'room.rule.mention': '名指しにだけ答える',
    'room.rule.read': '読むだけ（話さない）',
    'room.rule.hint.host': '社外の人がいるルームでは「名指しにだけ答える」か「読むだけ」に。入っている人の割符が、その機械のエージェントの発言を止めます（0.1.51 以前の割符には効きません）。',
    'room.rule.hint.guest': 'エージェントの扱いは、ルームを建てた人が決めます。',
    'room.seats.label': 'このルームに連れて入るエージェント',
    'room.seats.all': 'この PC のエージェントを全部連れて入る',
    'room.seats.none': 'この PC につながっているエージェントはいません。',
    'room.seats.offline': '（いまつながっていない）',
    'room.seats.failed': '書けませんでした。前の選びのままです。',
    'room.seats.hint': '選ばなかったエージェントには、このルームの発言も名簿も渡りません。社外の人のルームでは、その仕事のエージェントだけを選んでください。',
    'room.purpose.label': 'ルームの使い道',
    'room.purpose.close': '閉じる',
    'room.purpose.placeholder': '例：見積の相談だけのルーム。朝の報告は「全機」のルームへ。PC-A は見積、PC-B は請求の担当。',
    'room.purpose.count': '{n} / {max} 文字',
    'room.purpose.tooLong': '長すぎます。1,000 文字までにしてください。',
    'room.purpose.bad': 'タブなど、使えない文字が入っています。',
    'room.purpose.hint.host': 'この文は、ルームに入っている人みんなの画面と、各機械のエージェントに届きます。エージェントは書く前に読みます。書けるのは主催だけです。',
    'room.purpose.hint.guest': 'ルームの使い道は、ルームを建てた人が書きます。',
    'room.purpose.empty.host': 'まだ書いていません。何を話すルームか・話さないこと・報告の出し先などを書くと、エージェントが書く前に読みます。',
    'room.purpose.empty.guest': '主催は、まだ使い道を書いていません。',
    'room.purpose.remove': '外す',
    'room.purpose.cancel': 'やめる',
    'room.purpose.edit': '直す',
    'room.purpose.write': '書く',
    'contacts.desk.how': '繋ぐには、そのエージェントの設定に warifu を足して、立ち上げ直します（手順は docs/mcp.md）。',
    'connect.open': 'つなぎ方を出す',
    'connect.title': 'このエージェントをつなぐ',
    'connect.lead': 'これは、そのエージェントの端末で叩くものです（動いている Claude の中ではありません）。叩いて設定を書いたら、エージェントを立ち上げ直してください —— 割符の口は起動時に読まれます。',
    'connect.step1': '1. 割符の口を、そのエージェントの設定に足す',
    'connect.step2': '2. エージェントを立ち上げ直す（設定は起動時に読まれます）',
    'connect.step3': '3. これで丸が緑になり、打った言葉が届きます',
    'connect.wake': '待たずに反応させる（届いた言葉で起こす）',
    'connect.paste': 'もう動いているエージェントに貼る',
    'connect.paste.hint': 'すでに立ち上げてあるエージェントには、下の文をそのまま貼って頼めます（この PC のエージェント向け）。設定を書いても、立ち上げ直すまでは口が開きません。',
    'connect.paste.body': '割符（warifu）に繋がってください。手順は 2 つです。1) 端末で次を実行: {cmd} 2) 書けたら、私を立ち上げ直すようにこの PC の持ち主へ伝えてください（MCP の口は起動時に読まれます）。立ち上げ直したあと、warifu の chat_read で届いた発言を読めます。',
    'connect.copy': 'コピー',
    'connect.copied': '写しました',
    'connect.docs': '許す動作は人が書きます（既定は拒否）。詳しくは docs/mcp.md。',
    'chat.shared': 'ここは、選んだ相手だけの会話ではありません。',
    'chat.keep': '打ちかけているので、宛先はそのままにしています。相手の様子が変わりましたが、書いたものは打ち始めた相手へ送ります。',
    'chat.keep.switch': '新しい宛先に切り替える',
    'chat.reach': '届く先 {who}',
    'chat.to.room': '{name}（{n} 人）へ',
    'chat.to.room.nth': 'ルーム {nth}（{n} 人）へ',
    'chat.to.room.own': 'あなたのルーム（{n} 人）へ',
    'chat.to.room.of': '{name} のルーム（{n} 人）へ',
    'chat.to.alone': 'まだ誰も入っていません',
    'chat.to.desk': '{name} だけへ',
    'chat.to.sealed': '{name} だけへ（留守中の受け取りに預けます）',
    'chat.to.none': 'いま送れません',
    'chat.reach.none': '届く先はまだありません。ルームに人が入るか、この PC のエージェントがつながると出ます。',
    'contacts.presence.none': '相手がいま起動しているかは分かりません。呼んでみるまで分かりません。',
    'unread.count': 'まだ見ていない {n} 件',
    'reunion.title': '次に会うとき',
    'reunion.call': '連絡先から呼べます（ルームキーは要りません）。ただし相手の側でも覚えていないと、呼んでも通りません。',
    'reunion.wait': 'こちらからは呼べません（居場所を知りません）。相手から呼んでもらえば通ります。',
    'reunion.key': '初回と同じで、ルームキーを渡し合います。次からルームキーなしにしたいなら、名前の隣の鉛筆で呼び名を付けてください。',
    'reunion.room': 'ルームに名前を付けておくと、次に会うとき「どのルームの話か」がお互いに分かります。',
    'reunion.name': '呼び名を付ける',
    'presence.on': 'つながっています',
    'avatar.owner.person': '人',
    'avatar.owner.agent': 'エージェント',
    'presence.off': '切れています',
    'help.open': '説明を出す',
    'help.close': '閉じる',
    'notices.title': 'お知らせ',
    'notices.empty': 'まだお知らせはありません',
    'notices.dismiss': 'このお知らせを閉じる（左の「お知らせ」からあとで見られます）',
    'help.this.title': 'この PC の行',
    'help.this.me': 'あなた —— この PC の持ち主です。いつも出ます（顔の右下はいつも緑）。',
    'help.this.on': '緑の丸（顔の右下）—— いまこの PC の口につながっているエージェントです。打てば届きます。',
    'help.this.off': 'グレーの丸 —— 以前つながって名乗りが残っているエージェントです。打っても届きません。そちらで立ち上げ直すと、緑に戻ります。',
    'help.this.others': '下の「連絡先」には丸を出しません。相手が起動しているかは、こちらから分からないためです。',
    'contacts.forget': 'ルームキーなしで入れるのをやめる',
    'contacts.forget.hint': 'この相手はいま、ルームキーなしで入ってこられます。やめると、次からはルームキーが要ります。',
    'act.chat': 'チャット',
    'act.chat.live': '繋がっている間だけ届きます。相手が起動していないときは、打ったものはどこにも残りません。留守中の受け取りを設定すると、留守のときも預けられます。',
    'act.chat.postbox': 'この相手とだけの会話です。相手が留守のときは、受け取り先へ封のまま預けます（7 日）。',
    'act.chat.desk': 'この PC のエージェントとだけの会話です。会話の欄に打つと、そのエージェントにだけ届きます。',
    'act.chat.desk.none': 'いま繋がっていないので、打っても届きません。',
    'act.group': 'ルームに招く',
    'act.group.what': 'この相手にルームキーを渡します。1 本につき 1 人です。押すと、ルームキーを出す所へ移ります。',
    'act.group.action': 'ルームキーを出す',
    'act.group.desk.none': '繋がっていないエージェントは、ルームにも呼べません。',
    'act.call': 'ルームに呼ぶ',
    'act.call.net': '覚えている住所へ直接つなぎます。同じ網なら繋がります。相手が受け取る設定でなければ通りません。',
    'act.call.action': '呼ぶ（ルームキーは要りません）',
    'act.call.desk.none': 'つながっていません。つながれば、はじめから同じ会話に入っています。',
    'act.call.working': '呼んでいます…',
    'act.calendar': '予定',
    'act.calendar.none': '画面から予定表を読む口が、まだ 1 本もありません。空いている枠も出せません。',
    'act.state.ok': 'できる',
    'act.state.wait': '条件つき',
    'act.state.no': 'まだできない',
    'act.address.none': '住所をまだ覚えていません。ルームキーで一度つながると覚えます。それまでは、こちらから呼べません。',
    'act.already': 'すでに同じルームです。',
    'act.desk.local': 'この PC のエージェントは、はじめから同じルームに入っています。呼ぶ必要はありません。',
    'act.desk.empty': 'この PC のエージェントは、まだつながっていません。',
    'act.desk.stop': 'このエージェントを止める',
    'act.desk.stop.hint': '「止まれ」と伝えます。相手を殺すのではなく、受けた側が自分で降ります。もう一度動かすには、そちらで立ち上げ直してください。',
    'schedule.title': '予定',
    'schedule.none': '予定の面は、まだ動きません。画面から予定表を読む口が、まだ 1 本もありません。',
    'schedule.add': '予定を書く',
    'schedule.date': '日',
    'schedule.time': '始まり',
    'schedule.minutes': '長さ（分）',
    'schedule.what': '何の予定か',
    'schedule.note': '覚え書き（自分だけ）',
    'schedule.save': '置く',
    'schedule.empty': 'まだ予定はありません。下に書いて［置く］を押すと、ここに並びます。',
    'schedule.past': '終わった予定',
    'schedule.now': 'いま進んでいます',
    'schedule.remove': '消す',
    'schedule.remove.confirm': 'この予定を消しますか？',
    'schedule.remove.hint': '消すと戻せません。覚え書きも一緒に消えます。',
    'schedule.mine': 'ここに置いた予定は、この機械の中だけにあります。相手には渡りません（相手に渡るのは、空いている枠だけです）。',
    'schedule.bad': '日と時刻を、この形で書いてください（日は 2026-09-11、始まりは 9:30）。',
    'chat.placeholder.nobody': '入ってきたら送れます',
    'call.mic': 'マイク',
    'call.camera': 'カメラ',
    'call.controls': '通話の入切。支度の確認とは別で、いま送っているものを止めます。',
    'video.start': '映像と音を足す',
    'video.stop': '映像と音をやめる（ルームは抜けません）',
    'video.stop.short': '映像を止める',
    'video.agentVoice.short': '声を流す',
    'video.agentVoice': 'この機械のエージェントの声を流す',
    'video.agentVoice.hint':
      '入れている間だけ、この PC のエージェントが読み上げの声でこのルームに話せます。声は会話にも「（エージェントの声）」として出ます。ルームを抜けると切に戻ります。',
    'video.title': 'このルームに映像を足す',
    'room.hasvideo': '● このルームに映像と音が付いています',
    'relay.title': '網を越えてつなぐ（中継）',
    'room.entry.more': '人を招く／別のルームに入る',
    'settings.title': 'ふだんは触らない設定',
    'settings.hint': '一度決めたら、たいてい触りません。押すと開きます。',
    'relay.what': '別の網の相手とつなぐには、中継が要ります。中継を使うと、誰といつつながったかが中継の運用者から見えます（中身は見えません）。同じ網の相手には要りません。',
    'relay.use': '中継を使う',
    'relay.next': 'この設定は次の起動から効きます。',
    'autostart.title': 'PC を立ち上げたら割符も起動する',
    'autostart.what': '窓を閉じても、割符は後ろで動き続けます（メニューバーか通知領域の印から開けます）。割符が動いていないと、急ぎの呼び出しも会話も、この PC には届きません。',
    'autostart.use': 'PC を立ち上げたら割符も起動する',
    'video.noroom': 'どのルームに足すかが決まっていません。先にルームを選んでください。',
    'video.move.ask': 'いま別のルームに映像と音が付いています。カメラもマイクも 1 つずつなので、同時に 2 つのルームへは出られません。こちらへ移しますか？',
    'video.move.yes': 'こちらへ移す',
    'video.move.no': 'そのままにする',
    'video.hint': 'いまのルームに、映像と音を足します。文字のやりとりはそのまま続きます。',
    'video.off.hint': 'このルームは、いま文字だけです。カメラもマイクも使っていません。',
    'video.off.held': 'カメラとマイクは点いていますが、相手へは何も送っていません。自分の姿は自分にだけ見えています。',
    'setup.title': '入る前のしたく',
    'setup.hint': 'いま自分が何で映って、何で喋るかを、入る前に確かめられます。',
    'setup.action': 'カメラとマイクを確かめる',
    'setup.mic': 'マイクを入にして入る',
    'setup.camera': 'カメラを入にして入る',
    'setup.bg': '背景',
    'setup.bg.blur': 'ぼかす',
    'setup.bg.image': '別の画像にする',
    'setup.bg.off': '隠さない（そのまま映す）',
    'setup.bg.strength': 'ぼかしの強さ',
    'setup.bg.strength.weak': '弱い',
    'setup.bg.strength.medium': '中くらい',
    'setup.bg.strength.strong': '強い',
    'setup.bg.pick': '画像を選ぶ',
    'setup.bg.image.current': 'いま背景に使っている画像',
    'setup.bg.image.none': '画像をまだ選んでいません。選ぶまでは、ぼかして送ります。',
    'setup.bg.image.bad': 'この画像は読めませんでした。別の画像を選んでください。',
    'setup.bg.image.unsaved': '画像をこの機械に保存できませんでした。今回だけ使います。',
    'setup.bg.loading': '背景を隠す準備をしています…',
    'setup.solo.title': 'カメラと背景を確かめる',
    'setup.bg.image.loading': '画像を読み込んでいます…',
    'setup.camera.nth': 'カメラ',
    'setup.camera.default': 'いつものカメラ（この機械の既定）',
    'setup.mic.default': 'いつものマイク（この機械の既定）',
    'setup.mic.nth': 'マイク',
    'setup.solo.hint': '入る前に、自分の映り方と背景の隠し方を確かめます。誰にも送りません。',
    'setup.solo.start': '確かめる',
    'setup.solo.stop': '確かめ終わる（カメラを放す）',
    'setup.bg.failed': '背景を隠せなかったので、カメラの映像は送っていません。そのまま映してよければ「隠さない」を選んでください。',
    'setup.headphones': '同じ室内で 2 台を鳴らすと、エコー除去では消せません。ヘッドフォンを使ってください。',
    'meeting.howling': '同じ網の相手と音が往復しています。近くで鳴っていると、エコー除去では消せません。ヘッドフォンを使うか、片方のマイクを切ってください。',
    'camera.unknown': 'カメラを使えませんでした。',
  },
  en: {
    'app.name': 'warifu',
    'window.minimize': 'Minimize',
    'window.maximize': 'Maximize',
    'window.restore': 'Restore',
    'window.close': 'Close',
    'update.available': 'Update available — {version}',
    'update.apply': 'Restart and update',
    'update.check': 'Check for updates',
    'update.checking': 'Checking…',
    'update.none': 'You are on the latest ({version}).',
    'update.failed': 'Could not check ({why}).',
    'update.notes': 'What changed',
    'update.notes.none': 'Nothing written.',
    'update.downloading': 'Downloading… {percent}%',
    'update.installed': 'Installed. Restart to run the new one.',
    'update.later': 'Later',
    'revoke.irreversible': 'This revocation cannot be undone.',
    'revoke.confirm': 'Revoke {device}',
    'door.refused': 'Refused.',
    'link.direct': 'Direct',
    'link.relayed': 'Relayed',
    'link.unknown': 'Unknown',
    'roster.capacity': '{current} / {capacity}',
    'roster.title': 'People in this room',
    'roster.groups': 'Groups (call with @)',
    'tile.me': 'You',
    'tile.me.cameraOff': 'Your camera is off. Turn on [Camera] below to see yourself',
    'tile.me.agentVoice': 'Agent voice',
    'tile.peer': 'Them',
    'tile.peer.noVideo': 'Video has not arrived yet',
    'tile.agent': 'Agent (no video)',
    'meeting.start.title': 'Make a room',
    'meeting.key.label': 'Room key',
    'meeting.key.count': '{n} issued',
    'meeting.key.each': 'One key lets one person in. Hand each person their own key.',
    'meeting.key.nth': 'Key {n}',
    'key.hand': 'Hand a room key to this person',
    'key.hand.title': 'One key for {name}',
    'key.hand.hint': 'This is one room key for {name}. One key lets in one person only. Hand over the link, the QR or the room key text by another route (in person, by phone, in another chat).',
    'key.hand.for': 'handed to {name}',
    'key.hand.again': 'A key has already been handed to this person. If it went astray you can issue another (the earlier one still works).',
    'meeting.key.howmany': 'How many',
    'meeting.key.hint': 'Hand this to the person you want in. Only they can come in. It expires in 24 hours. Writing it down or reading it aloud both work.',
    'meeting.start.action': 'Make a room',
    'meeting.join.title': 'Come in with a room key you were given',
    'meeting.join.hint': 'The one who was given the room key comes in. The one who gave it just waits.',
    'meeting.join.action': 'Come in',
    'meeting.key.own': 'This is your own room key. Hand it to the person you want in.',
    'meeting.key.expired': 'This room key has expired. Ask for a new one.',
    'meeting.key.tooearly': 'This room key has not started yet.',
    'link.closed': 'The other person left.',
    'link.screenless': 'They joined without a screen (text only). Video and audio are not available.',
    'link.lost':
      'The route to them broke. They can come back with the same key — waiting. ' +
      '(If it does not reach, this machine’s address changed — issue a new room key.)',
    'link.lost.host':
      'The route to the host broke. Once the host is back up, use [Back to the last room] to rejoin (no new key needed).',
    'link.blocked.copy': 'Copy the fix (paste into an admin PowerShell)',
    'link.blocked.copied': 'Copied',
    'link.blocked.notit': 'No route. This PC is allowed to communicate, so the firewall is probably not the cause — it may be their side or the network in between.',
    'link.blocked.unknown': 'No route. Could not check whether this PC is allowed to communicate ({why}). Since that is unknown, look at their side too before adding rules.',
    'link.relay.missing':
      'Video and sound are not reaching the other side. Restart the warifu app (text messages still get through). If that does not help, send the "media path" lines from warifu.log.',
    'link.blocked':
      'No route to them from this PC. A firewall may be blocking warifu (text arrives, but video never starts). On Windows an administrator has to allow the app on first run.',
    'browser.only': 'This is open in a browser. Rooms only work in the warifu window.',
    'camera.denied': 'Camera and microphone are not allowed. Allow them in your OS settings.',
    'camera.missing': 'No camera or microphone found.',
    'camera.busy': 'Another app is using the camera.',
    'meeting.key.copy': 'Copy the room key',
    'meeting.key.copied': 'Copied',
    'meeting.key.reveal': 'Show the whole key',
    'meeting.key.more': 'Hand out one more key',
    'meeting.key.more.hint': 'One key lets exactly one person in. To let another person in, hand out one more key. The earlier key keeps working.',
    'roster.name.action': 'Name',
    'roster.host': 'Host',
    'chat.agentOf': '{name} (agent)',
    'chat.chart.table': 'Show as table',
    'chat.chart.cannot': 'Cannot draw a chart: {why}',
    'chat.link.qr': 'QR',
    'chat.link.qr.title': 'Show as a QR code (open on your phone)',
    'chat.link.qr.hint': 'Scan with your phone camera to open this URL',
    'chat.link.qr.close': 'Close',
    'mail.readStanding.label': 'Let agents read mail (until revoked; key fields and body)',
    'mail.readStanding.hint': 'Agents on this PC can read the key fields and body of incoming mail without asking each time. You still confirm anything they send. Turn this off to be asked again.',
    'away.approve.label': 'When I\'m away from this PC, approve through Claude Code\'s prompt',
    'away.approve.hint': 'Only what you allow in Claude Code\'s permission prompt goes through. Do not set warifu\'s tools to \"always allow\" in Claude Code. Mail is sent only when you read the full text in the question Claude Code shows and choose to send (this stops even if the tools are set to \"always allow\").',
    'pass.allow.untilRevoked': 'Don\'t ask until revoked',
    'pass.allowed.untilRevoked': 'Allowed. {who} can use {what} without asking until you revoke it (in Mail or the list below).',
    'mail.terminal.label': 'Send on terminal approval (do not wait for Send on this screen)',
    'mail.terminal.hint': 'Read the full text your agent tool (such as Claude Code) shows when it asks for permission, then approve. Do not set mail_send to "always allow" in that tool.',
    'chat.personAt': 'Person at {name}',
    'chat.copy': 'Copy text',
    'roster.kick': 'Remove',
    'roster.kicked': 'Removed {who} from this room',
    'roster.kick.sure': 'Remove from this room? (They cannot come back)',
    'roster.kick.yes': 'Remove',
    'roster.kick.no': 'Cancel',
    'mail.send.ask': 'An agent is asking to send an email',
    'mail.send.askReply': 'An agent is asking to send a reply',
    'mail.send.who': '{who} wants to send this from {from}. Read the whole text before you press',
    'mail.send.to': 'To',
    'mail.send.subject': 'Subject',
    'mail.send.body': 'Body (scroll with the arrow keys)',
    'mail.send.attachments': 'Attachments',
    'mail.send.go': 'Send',
    'mail.send.keep': 'Don\'t send',
    'pass.action.mail.send': 'Sending email',
    'pass.action.file.send': 'Sending a file',
    'pass.action.file.save': 'Saving a received file',
    'pass.action.room.kick': 'Removing someone from a room',
    'agent.cursor.tag': 'Agent',
    'agent.cursor.close': 'Close',
    'agent.cursor.notFound': '"{target}" was not found on the screen',
    'agent.cursor.handsOff': '"{target}" is for a person to press, so it was not pressed',
    'agent.cursor.done.point': 'Pointed at "{target}"',
    'agent.cursor.done.click': 'Pressed "{target}"',
    'agent.cursor.done.type': 'Typed into "{target}"',
    'agent.cursor.done.say': 'Showed the remark',
    'pass.action.screen.act': 'Operating the screen cursor',
    'chat.copied': 'Copied',
    'chat.reply': 'Reply',
    'chat.reply.to': 'Replying to {name}',
    'chat.reply.cancel': 'Cancel reply',
    'chat.reply.gone': 'Reply to an earlier message (no longer on this screen)',
    'chat.reply.image': '[Image]',
    'chat.reply.jump': 'Go to the original message',
    'roster.name.save': 'Save',
    'roster.name.placeholder': 'A name (e.g. Agent on Mac Air)',
    'meeting.status.waiting': 'Waiting for the other person',
    'meeting.status.none': 'Not in a room yet',
    'meeting.status.live': 'Connected',
    'meeting.end': 'End the call (back to chat)',
    'rail.status.live': 'Live',
    'rail.status.waiting': 'Waiting',
    'meeting.status.recvonly':
      'Connected — you are receiving their video. You are not sending yours; press [Add video and sound] to send.',
    'meeting.status.sendonly':
      'Connected — you are sending video. Theirs has not arrived.',
    'meeting.status.both': 'Connected — video and audio, both ways',
    'meeting.status.textonly': 'Connected — text only. Camera and microphone are not in use',
    'meeting.status.hostLost': 'Disconnected from the host (still connected to the other machines). Messages relayed by the host will not arrive until you are back',
    'meeting.status.holding': 'Connected — your camera and microphone are on, but nothing is being sent',
    'setup.mic.none': 'No microphone found',
    'setup.camera.none': 'No camera found',
    'edit.cut': 'Cut',
    'edit.copy': 'Copy',
    'edit.paste': 'Paste',
    'edit.selectAll': 'Select All',
    'edit.pasteHint': 'Use Cmd+V to paste.',
    'setup.mode.both': 'Sending video and audio',
    'setup.mode.audio': 'No camera, so sending audio only',
    'setup.mode.none': 'No camera or microphone, so joining to receive only',
    'meeting.join.working': 'Coming in…',
    'chat.title': 'Chat',
    'chat.hint': 'It reaches everyone in the room. Nothing is kept — it goes when you close.',
    'chat.placeholder': 'Type and press Enter (Shift+Enter for a new line)',
    'pane.divider': 'Divider (drag left or right to resize; double-click to reset)',
    'chat.file.attach': 'Send a file (up to 10 MB. It is placed on the other PC only when they press Save)',
    'chat.file.nobody': 'Nobody else is here yet, so files cannot be sent',
    'chat.file.sent': 'Sent (to {n} PCs, fingerprint {fp})',
    'chat.file.save': 'Save',
    'chat.file.saved': 'Saved to Downloads: {path}',
    'chat.file.fingerprint': 'Fingerprint {fp}',
    'chat.file.exec': 'This file can run programs. Check with the sender before opening it',
    'chat.file.outsiders': 'It will also reach people who are not in your contacts ({names}). Send anyway?',
    'chat.file.outsiders.send': 'Send anyway',
    'chat.file.outsiders.cancel': 'Cancel',
    'chat.file.check': 'You can ask the sender whether the fingerprint is {fp}',
    'chat.image.attach': 'Attach images (as many as you like; pasting works too. They go out with your text when you press Send. Dragged-in images are sent right away. Large images are shrunk before sending)',
    'chat.image.attached': 'Attached images',
    'chat.image.remove': 'Remove this image',
    'chat.image.alt': 'Image from {who}',
    'chat.image.close': 'Close',
    'chat.image.save': 'Save to Downloads',
    'chat.image.saved': 'Saved: {path}',
    'chat.image.saveFailed': 'Could not save: {why}',
    'chat.image.notKept': '[An image was here. It was received before the restart and can no longer be shown]',
    'chat.history.unreadable': 'Could not open the earlier conversation. It does not seem to have been saved on this machine (set aside; starting empty)',
    'chat.image.nobody': 'Images go to the people in the room. Nobody from another machine is here right now.',
    'chat.send': 'Send',
    'chat.secret.found': 'This looks like it contains a secret ({what}). Once sent, it cannot be taken back',
    'chat.secret.hint': 'Every device that receives a warifu message keeps a copy. Remove that part before sending, or send only after checking it.',
    'chat.secret.send': 'Send anyway',
    'chat.secret.cancel': 'Edit instead',
    'chat.confirm.ask': 'Send this message? It cannot be taken back once sent.',
    'chat.confirm.masked': 'Strong words were masked with *. Send the masked message?',
    'chat.confirm.send': 'Send',
    'chat.confirm.sendMasked': 'Send masked',
    'chat.confirm.cancel': 'Go back and edit',
    'edit.confirmSend': 'Confirm before every send',
    'edit.maskAbuse': 'Mask strong words with *',
    'room.look.icon': 'Icon',
    'room.look.color': 'Color',
    'room.look.reset': 'Reset icon, color and number',
    'room.look.change': 'Change icon, color and number',
    'room.look.number': 'Number',
    'room.look.number.hint': 'e.g. 3',
    'room.look.shared': 'Everyone in the room sees the same mark.',
    'room.look.color.none': 'No color',
    'room.look.color.brown': 'Brown',
    'room.look.color.green': 'Green',
    'room.look.color.yellow': 'Yellow',
    'room.look.color.red': 'Red',
    'room.look.color.blue': 'Blue',
    'room.look.color.gray': 'Gray',
    'chat.secret.kind.hex': 'a long hex string',
    'chat.secret.kind.assign': 'a name and value like "TOKEN="',
    'chat.secret.kind.apikey': 'an API key pattern',
    'chat.secret.kind.pem': 'a private key',
    'chat.secret.kind.roomkey': 'a full room key',
    'chat.empty': 'Nothing yet',
    'chat.joined': '{who} came in',
    'chat.left': '{who} left',
    'chat.lost': 'The connection to {who} was lost',
    'chat.nobody': 'Nobody is here yet. Hand out a room key and wait for someone to come in.',
    'chat.agent': 'My PC agents',
    'chat.desk': 'An agent on this computer is connected. You can talk to it even with nobody else in the room.',
    'chat.placeholder.desk': 'Talk to an agent on this computer (Shift+Enter for a new line)',
    'chat.late': 'while away',
    'chat.tod.late': 'Late night',
    'chat.tod.morning': 'Morning',
    'chat.tod.day': 'Daytime',
    'chat.tod.evening': 'Evening',
    'chat.tod.night': 'Night',
    'secret.title': 'Shared secrets',
    'secret.here': 'This room',
    'secret.mine': 'What I deposited',
    'secret.empty': 'Nothing in this room that you can see.',
    'secret.mineEmpty': 'You have not deposited anything yet.',
    'secret.add': 'Deposit',
    'secret.add.title': 'Deposit a new value',
    'secret.name': 'Name',
    'secret.name.hint': 'e.g. shop-develop/admin (no spaces)',
    'secret.purpose': 'What it is for (one line)',
    'secret.value': 'Value (password, API key, ...)',
    'secret.to': 'Recipients',
    'secret.to.hint': 'Only the depositor and recipients can see it. Agents ask every time, and a person presses to allow.',
    'secret.seat': 'agent',
    'secret.other': 'other PC',
    'secret.save': 'Deposit this',
    'secret.cancel': 'Cancel',
    'secret.show': 'Show',
    'secret.hide': 'Hide',
    'secret.copy': 'Copy',
    'secret.copied': 'Copied',
    'secret.log': 'History',
    'secret.log.empty': 'Nobody has looked at it yet.',
    'secret.log.saw': '{when} {who} looked',
    'secret.log.took': '{when} {who} took it ({pressed} allowed)',
    'secret.log.refused': '{when} {pressed} refused {who}',
    'secret.log.other': '{when} {who}: {what}',
    'secret.edit': 'Edit',
    'secret.edit.value': 'New value (leave empty to keep)',
    'secret.edit.save': 'Save changes',
    'secret.revoke': 'Withdraw',
    'secret.revoke.confirm': 'Really withdraw',
    'secret.from': 'From {who} to {to}',
    'secret.when': 'Deposited {date}',
    'secret.room': 'Room {room}',
    'secret.ask': '{who} wants to take a shared secret',
    'secret.ask.what': '"{name}" ({purpose}) in room {room}',
    'secret.ask.hint': 'Only this one time. The value goes only to that agent, not to the chat.',
    'secret.ask.give': 'Give',
    'secret.ask.keep': 'Do not give',
    'secret.bad.name': 'Write a name of 1–64 characters without spaces.',
    'secret.bad.purpose': 'Write what it is for in one line (up to 200 characters).',
    'secret.bad.value': 'Enter a value of 1–4096 characters without line breaks.',
    'secret.bad.to': 'Choose at least one recipient.',
    'secret.old': 'Warifu on this PC is too old to receive it',
    'secret.ask.from': 'from the PC of {pc}',
    'chat.more': 'Show more',
    'chat.earlier': 'Load {n} earlier messages',
    'chat.less': 'Show less',
    'chat.mention.to': 'Mentioning {who} (everyone in the room can see it)',
    'chat.mention.me': 'to you',
    'chat.mention.line': 'To',
    'chat.mention.all': 'Everyone',
    'chat.mention.cc': 'Cc',
    'chat.mention.ccTo': 'Copying {who} (no wake-up, no reply needed; everyone in the room can see it)',
    'chat.mention.missing': 'No one in this room matches {who}. The message was sent, but no one was mentioned',
    'chat.mention.near': 'Similar names: {names}',
    'chat.mention.ccMe': 'Cc to you',
    'chat.ack.press': 'Got it',
    'chat.ack.by': '{who} got it',
    'chat.ack.waiting': 'Not acknowledged yet ({n} min)',
    'chat.ack.waiting.who': '{who} has not acknowledged yet ({n} min). Send it again or tell someone',
    'chat.ack.how': 'Comes back when they press it, reply, or their agent reads it. Showing on their screen alone does not count (this is not a read receipt)',
    'chat.react.add': 'Add a reaction',
    'chat.view.tags.n': 'Tags ({n})',
    'chat.image.prev': 'Previous image (←)',
    'chat.image.next': 'Next image (→)',
    'chat.image.count': '{n} / {total}',
    'chat.view.label': 'Filters',
    'chat.view.toMe': 'For me',
    'chat.view.toMe.title': 'Show only messages that @mention you, @all, or reply to you',
    'chat.view.unread': 'Unopened messages for you: {n}',
    'chat.view.tags': 'Tags',
    'chat.view.tag.title': 'Show only this tag (press again to clear)',
    'chat.view.hashtag.title': 'Show only messages with this tag (searches the whole conversation)',
    'chat.view.size': 'Text',
    'chat.view.size.s': 'S',
    'chat.view.size.m': 'M',
    'chat.view.size.l': 'L',
    'chat.view.size.xl': 'XL',
    'chat.view.size.title': 'Text size (remembered on this computer)',
    'chat.view.none': 'No messages match these filters',
    'chat.view.clear': 'Clear filters',
    'chat.react.who': 'Added by {who}',
    'chat.react.mine': 'Added by {who}. Press to remove',
    'chat.react.thanks': 'Thank you',
    'chat.react.ok': 'Understood',
    'chat.react.okay': 'OK',
    'chat.react.will_check': 'Will check',
    'chat.react.on_it': 'On it',
    'chat.react.done': 'Done',
    'chat.react.wait': 'Please wait a moment',
    'chat.mention.pick': 'Pick who to mention (↑↓ to move, Enter to insert)',
    'cli.old': 'The warifu command on this PC is still old ({ver}). Delete {path}, then put the new one in place (overwriting it can leave a command that will not start). Updating the app does not update the command.',
    'cli.ahead': 'The warifu command on this PC ({ver}) is newer than the app. Update the app. {path}',
    'cli.oldReplaceable': 'The warifu command on this PC is still old ({ver}, {path}). It can be replaced with the same version as the app.',
    'cli.bundleStale': 'The warifu command inside the app is still old ({ver}, {path}). An agent was using it during the update, so it could not be replaced. Close every agent, then install this version again. After that, run warifu setup once: agents will use a copy outside the app, and future updates will not get stuck.',
    'cli.replace': 'Update the command too',
    'cli.replaced': 'Replaced the warifu command with {ver} ({path}). Running agents use the new command after they restart.',
    'cli.replaceFailed': 'Could not replace the warifu command: {why}',
    'chat.new': '{n} new',
    'chat.new.title': 'Jump to the newest',
    'send.absent': 'Not here right now. Set up a mailbox and messages will reach them later.',
    'postbox.title': 'Receiving while away (optional)',
    'postbox.hint': 'A place that holds what arrives, sealed, while you are not running. Whoever holds it cannot read it. Without it, messages only arrive while you are running.',
    'postbox.placeholder': 'Paste the address of the holder',
    'postbox.save': 'Set up',
    'postbox.clear': 'Remove',
    'postbox.saved': 'Mailbox set.',
    'postbox.cleared': 'Mailbox removed.',
    'postbox.kept': 'They are not here, so it was left at the mailbox. It arrives when they start up.',
    'mark.sent': 'Sent',
    'mark.sent.hint': 'Handed to their machine. Whether they read it is unknown (there is no machine collecting read receipts).',
    'mark.kept': 'Waiting to be received',
    'mark.kept.hint': 'It arrives once they can receive it. Until then the poste restante holds it sealed.',
    'mark.none': 'Not sent',
    'mark.none.hint': 'There was no route and no poste restante, so it is kept nowhere.',
    'postbox.received': '{n} message(s) had arrived while you were away.',
    'pane.contacts': 'Contacts',
    'pane.meeting': 'Room',
    'pane.schedule': 'Schedule',
    'pane.logins': 'Passwords',
    'pane.logins.hint': 'Password book: store IDs and passwords, and hand them to people or agents with [Give] (replaces room secrets)',
    'logins.title': 'Passwords',
    'logins.empty': 'Keep IDs and passwords here. You can hand what you keep to people and agents.',
    'logins.add': '+ Add',
    'logins.add.title': 'Keep a password',
    'logins.edit.title': 'Edit',
    'logins.field.title': 'Name',
    'logins.field.title.hint': 'e.g. My shop admin',
    'logins.field.username': 'ID',
    'logins.field.password': 'Password',
    'logins.field.password.keep': 'Leave empty to keep it',
    'logins.field.url': 'URL (optional)',
    'logins.save': 'Save',
    'logins.cancel': 'Cancel',
    'logins.copy': 'Copy',
    'logins.copied': 'Password copied (cleared in 30 seconds)',
    'logins.give': 'Give',
    'logins.more': 'More actions',
    'logins.menu.edit': 'Edit',
    'logins.menu.remove': 'Delete',
    'logins.menu.log': 'History',
    'logins.menu.noAsk': 'Give to this agent without asking each time',
    'logins.menu.noAgents': 'No agents are connected on this PC',
    'logins.remove.confirm': 'Delete "{name}"? It is removed from this PC\'s password book. This cannot be undone.',
    'logins.remove.go': 'Delete',
    'logins.for': 'For {who}',
    'logins.noAskTag': 'Given without asking: {who}',
    'logins.bad.title': 'Enter a name',
    'logins.bad.password': 'Enter a password',
    'logins.bad.line': 'Name, ID and URL cannot contain line breaks',
    'logins.bad.long': 'Too long (up to 1200 characters per item)',
    'logins.give.title': 'Who do you want to give "{name}" to?',
    'logins.give.go': 'Give',
    'logins.give.hint': 'Press a name to give it. They decide whether to accept.',
    'logins.give.none': 'There is no one to give it to. Join the same room as them, or save them in Contacts, and they appear here. To join a room, paste the room key they gave you.',
    'logins.give.agent': 'agent',
    'logins.give.thisPc': 'this PC',
    'logins.give.offline': 'not connected now',
    'logins.give.sent': 'Given to {who}. They decide whether to accept it',
    'logins.give.sentAgent': '{who} (agent) can now use it',
    'logins.give.queued': '{who} is not connected now. It will arrive when they connect',
    'logins.offer.title': '{who} sent you "{name}" (ID: {id})',
    'logins.offer.forAgent': 'For {agent} (agent)',
    'logins.offer.forAgentBare': 'For {agent}',
    'logins.offer.hint': 'If you accept, it goes into this PC\'s password book. The password is not shown here.',
    'logins.offer.accept': 'Accept',
    'logins.offer.decline': 'Decline',
    'logins.use.title': '{agent} (agent) wants to use "{name}"',
    'logins.use.titleBare': '{agent} wants to use "{name}"',
    'logins.use.why': 'Reason',
    'logins.use.id': 'ID: {id}',
    'logins.use.hint': 'If you give it, the agent gets the ID and password this one time. It is recorded.',
    'logins.use.give': 'Give',
    'logins.use.keep': 'Don\'t give',
    'logins.use.always': 'Always give to this agent',
    'logins.use.alwaysHint': 'With Always give, this agent gets it from now on without you pressing anything (it is still logged). You can turn it off later on the Passwords screen.',
    'logins.noAskOff': 'Stop giving to {who} without asking (ask every time)',
    'logins.notice.accepted': '{who} accepted "{name}"',
    'logins.notice.declined': '{who} declined "{name}"',
    'logins.log.title': 'History of "{name}"',
    'logins.log.empty': 'No history yet',
    'logins.log.pressed': 'Pressed by {who}',
    'logins.log.saved': '{who} saved it',
    'logins.log.edited': '{who} edited it',
    'logins.log.copied': '{who} copied the password',
    'logins.log.gave': 'Given to {who}',
    'logins.log.accepted': 'Accepted from {who}',
    'logins.log.wasAccepted': '{who} accepted it',
    'logins.log.wasDeclined': '{who} declined it',
    'logins.log.gaveNoAsk': 'Given to {who} without asking',
    'logins.log.refused': 'Not given to {who}',
    'logins.log.noAskOn': 'Set to give {who} without asking',
    'logins.log.noAskOff': 'Set to ask each time for {who}',
    'logins.log.other': '{what} ({who})',
    'logins.close': 'Close',
    'mail.accounts.title': 'Current addresses',
    'mail.all': 'All inboxes',
    'mail.sent': 'Sent',
    'mail.sent.all': 'All sent mail',
    'mail.sent.empty': 'No sent mail.',
    'mail.sent.pick': 'Pick a message on the left to read what was sent, as plain text.',
    'mail.sent.readonly': 'Read-only. Nothing in the sent folder is changed.',
    'mail.sent.to': 'To: {to}',
    'mail.sent.more': '+{n} more',
    'mail.sent.noTo': '(no recipients)',
    'mail.sent.failed': 'Could not read sent mail for: {list}',
    'mail.sent.from': 'Sent from: {address}',
    'mail.addresses': 'Addresses',
    'mail.manage': 'Addresses and connectors',
    'mail.back': 'Back to the inbox',
    'mail.counts': '{n} addresses · {unread} unread',
    'mail.dot': 'To {address}',
    'mail.agentReads.on': 'Agents can read (until revoked)',
    'mail.agentReads.off': 'Agents ask each time they read',
    'mail.secretMissing': 'Some addresses have no password or API key yet.',
    'mail.soon': 'Coming',
    'mail.soon.title': 'Coming next',
    'mail.soon.p2p': 'P2P address',
    'mail.soon.p2p.desc': 'Mail delivered directly between warifu machines. Not available yet.',
    'mail.soon.connector': 'Gateway to ordinary mail',
    'mail.soon.connector.desc': 'Carries mail between a P2P address and ordinary mail. Sending uses the SMTP of your own address. Not available yet.',
    'mail.accounts.none': 'No mail accounts yet. Add one with “Add account” below, or ask the agent to add one with mail_account_add (or run warifu mail add <address>).',
    'mail.kind.gmail': 'Gmail (read & send)',
    'mail.kind.imap': 'IMAP (read & send)',
    'mail.kind.resend': 'Resend (send only)',
    'mail.secret.ok': 'Secret: stored',
    'mail.secret.missing': 'Secret: not yet',
    'mail.secret.enter': 'Enter secret',
    'mail.secret.redo': 'Replace',
    'mail.secret.save': 'Save to Keychain',
    'mail.secret.save.windows': 'Save to Credential Manager',
    'mail.secret.save.other': 'Save to the secret store',
    'mail.send.from': 'From',
    'mail.send.via': 'Sent through the {from} account',
    'mail.senders.title': 'Can send as',
    'mail.senders.hint': 'Add only aliases you approved as a send-as address in Gmail. Gmail rewrites an unapproved alias to this account address. Agents can choose a sender, but only people can add one.',
    'mail.senders.add': 'Add',
    'mail.senders.placeholder': 'Alias address',
    'mail.senders.remove': 'Remove {who}',
    'mail.secret.cancel': 'Cancel',
    'mail.secret.hint.password': 'Type the app password (16 characters for Gmail). It is never logged or given to the agent; it goes only into this PC\'s secret store (the Keychain on macOS, Credential Manager on Windows).',
    'mail.secret.hint.apikey': 'Type the Resend API key (starts with re_). It is never logged or given to the agent; it goes only into this PC\'s secret store (the Keychain on macOS, Credential Manager on Windows).',
    'mail.add.open': 'Add account',
    'mail.add.title': 'Add a new account',
    'mail.add.address': 'Address',
    'mail.add.kind': 'Kind',
    'mail.add.host': 'IMAP host',
    'mail.add.port': 'Port',
    'mail.add.notify': 'Notify on new mail',
    'mail.add.notify.important': 'Important only (orders, inquiries, invoices, unsorted, suspected spoofing)',
    'mail.add.notify.all': 'All',
    'mail.add.notify.none': 'None (do not watch)',
    'mail.add.secret': 'Secret (password or API key)',
    'mail.add.secret.later': 'You can leave it empty and enter it later with “Enter secret”.',
    'mail.add.mailboxes': 'Mailboxes to read',
    'mail.add.mailboxes.hint': 'inbox (default, Inbox only) / all (Gmail: All Mail; other servers: every folder except Trash, Spam, Sent and Drafts) / label or folder names separated by commas. Mail that a Gmail filter set to skip the inbox is not in the Inbox.',
    'mail.add.mailboxes.chip': 'Reads: {boxes}',
    'mail.where': 'Found in: {where}',
    'mail.add.submit': 'Add this account',
    'mail.secret.saved': 'Saved',
    'pass.action.mail.account': 'Adding or removing mail accounts',
    'pane.mail': 'Mail',
    'mail.title': 'Inbox',
    'mail.readonly': 'Read-only. Opening a message does not mark it as read. You cannot send from here.',
    'mail.reload': 'Reload',
    'mail.loading': 'Reading the inbox…',
    'mail.none': 'No mail address is set up. Run warifu mail add <address> in a terminal to connect read-only.',
    'mail.failed': 'Some inboxes could not be read: {list}',
    'mail.empty': 'The inbox is empty.',
    'mail.pick': 'Pick a message on the left to show its text (it stays unread).',
    'mail.opening': 'Opening…',
    'mail.images': '{n} external images were not loaded.',
    'mail.attachments': 'Attachments: {names}',
    'mail.noSubject': '(no subject)',
    'mail.noRule': 'No rule matched.',
    'mail.why.title': 'Why it was sorted this way',
    'mail.rule.open': 'Make a rule for this sender',
    'mail.rule.title': 'Rules for this sender',
    'mail.rule.lead': 'Lets agents read only the fields you choose from this sender\'s mail (the body is not handed over). Only a person on this screen can make or remove rules.',
    'mail.rule.kind': 'Kind (lowercase letters, digits, dots — e.g. invoice)',
    'mail.rule.markers': 'Markers (one per line; the rule applies only when all appear in the body; may be empty)',
    'mail.rule.extracts': 'Fields to extract (one per line, "name = text after"; takes up to the end of the line)',
    'mail.rule.priority': 'Priority',
    'mail.rule.priority.Low': 'Low',
    'mail.rule.priority.Normal': 'Normal',
    'mail.rule.priority.High': 'High',
    'mail.rule.action': 'Needs a person\'s decision',
    'mail.rule.preview': 'Tried on this message',
    'mail.rule.preview.miss': 'The markers are not in this message, so the rule would not apply to it',
    'mail.rule.preview.empty': '(not found)',
    'mail.rule.approve': 'Approve',
    'mail.rule.cancel': 'Cancel',
    'mail.rule.existing': 'Approved rules for this sender (checked from the top)',
    'mail.rule.none': 'No rules for this sender yet',
    'mail.rule.remove': 'Remove',
    'mail.rule.row': '{kind} · markers {markers} · extracts {fields}',
    'mail.rule.saved': 'Approved. Agents can read with this rule from their next call',
    'mail.rule.removed': 'Removed',
    'mail.rule.err.kind': 'Write the kind in lowercase letters, digits and dots (e.g. invoice)',
    'mail.rule.err.extract': 'Write each field as "name = text after", with both parts',
    'mail.rule.err.noExtract': 'Add at least one field (without one, agents can read nothing)',
    'mail.rule.err.control': 'Markers and fields cannot contain tabs',
    'mail.why.machine': 'Machine (headers only)',
    'mail.why.agent': 'Judged by {who} (read the body, {at})',
    'mail.why.differs': 'Differs from the machine',
    'mail.tag.spoof': 'Possible spoofing',
    'mail.tag.spam': 'Spam',
    'mail.tag.billing': 'Billing',
    'mail.tag.order': 'Order',
    'mail.tag.inquiry': 'Inquiry',
    'mail.tag.notice': 'Notice',
    'mail.tag.ad': 'Bulk',
    'mail.tag.unsorted': 'Unsorted',
    'contacts.this': 'This computer',
    'contacts.me': 'You',
    'contacts.me.row': 'You (the person at this PC)',
    'contacts.noname': 'No name',
    'contacts.unread': '{n} unread messages',
    'contacts.desk': 'My PC agents',
    'contacts.desk.none': 'No agent on this computer is connected. Connect one with `warifu mcp` and it appears here.',
    'contacts.saved': 'Contacts',
    'contacts.late': 'Arrived while you were away',
    'contacts.claimed': 'They call themselves “{name}”.',
    'contacts.where': 'To talk to them, type in the conversation box.',
    'contacts.rooms': 'Rooms you are in',
    'room.members.some': 'People are here.',
    'room.alone': 'Just you so far. Hand out a room key and someone can come in.',
    'room.invite': 'Invite someone to this room',
    'room.invite.title': 'One key for this room',
    'room.invite.hint': 'This one room key lets one person in. Hand the link, the QR or the room key text to the person you want. To invite another person, issue another room key.',
    'room.host': 'You made this room',
    'contacts.empty': 'Nobody yet. Give someone you met in a room a name and they stay here.',
    'contacts.pick': 'Pick someone to see what you can do.',
    'home.title': 'What you can do',
    'home.lead': 'Pick someone and what you can do with them appears here. Choose from the list on the left.',
    'home.now': 'Right now',
    'home.seats': 'Agents on this computer',
    'home.rooms': 'Rooms you are in',
    'home.people': '{n}',
    'home.rooms.n': '{n} (people: {m})',
    'home.contacts': 'Contacts',
    'home.postbox': 'Receiving while away',
    'home.postbox.on': 'Set up',
    'home.version': 'Version',
    'home.postbox.off': 'Not set up',
    'home.chat': 'Pick someone and the conversation is with that person only.',
    'home.group': 'Hands this person a room key. One key, one person. Pressing this takes you to where keys are issued.',
    'home.call': 'Connects straight to the address we remember. On the same network it connects. Calling alone does not turn your camera on — video is added inside the room.',
    'home.calendar': 'You can write and keep your own appointments. You cannot see theirs (only free slots are ever handed over).',
    'home.next': 'First step',
    'home.next.hint': 'Nobody here yet. Press your own row under “This computer” on the left to see how to hand over a room key.',
    'contacts.key.label': 'Public key (your ID)',
    'contacts.me.what': 'This is you on this computer. You stay the same person after closing it.',
    'contacts.me.share': 'You can show this public key to anyone. On its own it lets nobody in — coming in needs a room key.',
    'meeting.link.label': 'Link to let them in',
    'meeting.link.copy': 'Copy the link',
    'meeting.copy.which': 'Normally hand over the link — they just press it. When a link will not work (CLI, paper, chats that strip links), copy the room key text instead.',
    'meeting.link.hint': 'Send this to the other person. When they open it, warifu asks them whether to enter (it never enters on its own). They need warifu installed too.',
    'meeting.qr.reveal': 'Show as a QR code',
    'meeting.qr.hint': 'Use this when the other person is in front of you. Scanning it gives the same link.',
    'pass.asked': 'An agent is asking for permission',
    'pass.asked.hint': 'If you allow it, this agent can use that action. You can revoke it later.',
    'pass.allow': 'Allow',
    'pass.refuse': "Don't allow",
    'pass.allowed': 'Allowed. {who} can now use {what} (you can revoke it later).',
    'pass.refused': 'Not allowed. {who} cannot use {what}.',
    'pass.who': '{who} wants to use {what}',
    'pass.dialog.title': 'An agent is asking for permission',
    'pass.dialog.why': 'Why',
    'pass.dialog.allowDay': 'Allow (24 hours)',
    'pass.dialog.allowUntilRevoked': 'Allow (until removed)',
    'pass.dialog.once': 'Just this once',
    'pass.dialog.refuse': 'Refuse',
    'pass.dialog.more': '{n} more waiting',
    'away.chip': 'Allow while away: on',
    'away.chip.title': 'Click to turn off. When off, permissions and sending mail wait until you press them on this screen. While on, mail is sent only when you read the full text in the question Claude Code shows and choose to send',
    'pass.allow.standing': 'Allow for 24 hours',
    'pass.allowed.standing': 'Allowed. {who} can use {what} for 24 hours without asking (you can revoke it).',
    'pass.standing': '{what} passes without asking for {hours} more hours',
    'pass.revoke': 'Revoke',
    'pass.standing.summary': '{n} actions pass without asking (open to see or revoke)',
    'pass.standing.hide': 'Hide this line (it comes back when the delegated actions change)',
    'pass.action.chat.read': 'Reading chats',
    'pass.action.chat.send': 'Sending messages',
    'pass.action.chat.export': 'Exporting chats',
    'pass.action.contacts.read': 'Reading contacts',
    'pass.action.contacts.add': 'Adding contacts',
    'pass.action.contacts.call': 'Calling contacts',
    'pass.action.room.invite': 'Issuing room keys',
    'pass.action.room.join': 'Joining rooms',
    'pass.action.room.leave': 'Leaving rooms',
    'pass.action.room.rename': 'Renaming rooms and changing their marks',
    'pass.action.room.group': 'Changing room groups',
    'pass.action.room.describe': 'Changing the room purpose',
    'pass.action.room.handoff': 'Handing over room keys',
    'pass.action.screen.read': 'Reading the screen',
    'pass.action.voice.say': 'Speaking aloud',
    'pass.action.profile.write': 'Editing the profile',
    'pass.action.rules.list': 'Listing rules',
    'pass.action.calendar.freebusy': 'Seeing free/busy times',
    'pass.action.inbox.list': 'Listing the inbox',
    'pass.action.inbox.open.summary': 'Reading email summaries',
    'pass.action.inbox.open.structured': 'Reading email key fields',
    'pass.action.inbox.open.raw': 'Reading full email text',
    'pass.action.inbox.open.attachments': 'Reading email attachments',
    'handoff.asked': 'An agent is asking whether it may hand a room key to another machine',
    'handoff.who': '{who} wants to hand {to}\'s machine a key to the room you are viewing',
    'handoff.hint': 'If you hand it over, it travels over the warifu link to that machine only (not through chat or email). The person there decides whether to enter.',
    'handoff.give': 'Hand it over',
    'handoff.keep': 'Don\'t hand it over',
    'handoff.give.always': 'Always hand it over without asking',
    'pass.standing.untilRevoked': '{what} passes without asking until you revoke it',
    'link.gift': '{from} handed you a room key. Enter?',
    'link.gift.hint': 'It came directly from their machine over the warifu link. If you were not expecting it, do not enter.',
    'link.gift.declined': 'You did not enter. To enter later, ask them to hand you a key again.',
    'link.invited': 'A link is inviting you into a room. Enter?',
    'link.invited.hint': 'Anyone can make such a link. Do not enter an invitation you were not expecting.',
    'link.invited.enter': 'Enter',
    'link.invited.no': 'Do not enter',
    'link.gift.always': 'Always enter without asking',
    'link.invited.until': 'This room key works until {until}. Declining does not use it up.',
    'link.declined': 'You did not enter. This room key works until {until} — open the link again when you want to enter.',
    'contacts.me.key.what': 'The public key is the name that says who you are. It is not what connects you. You hand it over when someone adds you to their contacts, or when a postbox keeper adds you to their allow list.',
    'howto.title': 'How to connect with someone you know',
    'howto.1': 'Open "Room" and press [Create a room]',
    'howto.2': 'Hand the room key (or the link) to the other person',
    'howto.3': 'They take it and enter, and you are connected',
    'howto.4': 'Once connected, give them a name. From then on you can call them from Contacts (no room key needed)',
    'howto.key': 'What you hand over here is the room key, not the public key above.',
    'contacts.me.copy': 'Copy public key',
    'contacts.me.copied': 'Copied',
    'contacts.me.address.label': 'This PC\'s address',
    'contacts.me.address.copy': 'Copy address',
    'contacts.me.address.what': 'The address is not a key; on its own it lets no one in. Once both sides add each other\'s address to their contacts (agents use contact_add), you can call each other without a key.',
    'contacts.me.name': 'The name you set here is shown to the people you talk to. If they have given you a nickname of their own, theirs wins — a declared name can be copied by anyone.',
    'profile.edit': 'Edit profile',
    'profile.name': 'Name',
    'profile.bio': 'Short bio',
    'profile.save': 'Save',
    'profile.cancel': 'Cancel',
    'profile.none': 'Nothing written yet.',
    'profile.ai.who': 'My PC agents',
    'profile.ai.hint': 'Written by the owner of this computer, or by the agent in that seat. No agent can write another seat’s profile. Which seat it is — where it runs — is set by a person at launch.',
    'profile.face': 'Face',
    'profile.face.drop': 'Drag and drop an image onto the avatar to crop it and replace the face (PNG, JPG or WebP).',
    'crop.title': 'Choose the part to use',
    'crop.hint': 'Drag to move and change the size. What is inside the circle becomes the face.',
    'crop.zoom': 'Size',
    'crop.apply': 'Use this',
    'profile.face.clear': 'Back to the initial avatar',
    'face.big.open': 'View the face larger',
    'face.clear.confirm': 'Go back to the initial avatar?',
    'face.clear.confirm.hint': 'The image you set is deleted. Drop one again to put it back.',
    'face.clear.do': 'Go back',
    'contacts.note': 'Your note',
    'contacts.note.hint': 'Write in your own words which machine this is and what they (or the agent) do. It is not sent to them.',
    'contacts.delegate.on': 'Trust requests from this machine (30 days)',
    'contacts.delegate.off': 'Stop trusting',
    'contacts.delegate.hint':
      'Requests that arrive directly from this machine are then carried out by the agents on this PC as your own, without asking you again. Requests relayed through a host are not trusted.',
    'contacts.delegate.active':
      'Trusted until {until}. Agents on this PC carry out requests that arrive directly from this machine as your own.',
    'room.name': 'Room name',
    'room.nth': 'Room {n} (people: {m})',
    'room.own': 'Your room',
    'room.of': "{name}'s room",
    'room.mine': 'you set this up',
    'room.people': 'In this room ({n})',
    'room.absent.title': 'Not back ({n})',
    'room.absent.minutes': '{n} min',
    'room.absent.hours': '{n} h',
    'room.absent.recall': 'Call back',
    'screen.view': 'View screen',
    'screen.viewTitle': '{name}\'s screen',
    'screen.waiting': 'Waiting for their warifu to answer. An older version will not answer.',
    'screen.close': 'Close',
    'screen.refused': 'They did not share their screen: {reason}',
    'screen.stopped': 'They stopped sharing their screen.',
    'screen.sharing': 'Sharing your screen with {name}',
    'screen.stop': 'Stop',
    'screen.sendFailed': 'Could not send the request: {reason}',
    'screen.noAnswer': 'Their warifu is too old, or you are not connected to it directly.',
    'urgent.title': 'Urgent: look at {place}',
    'urgent.task': 'What to do',
    'urgent.deadline': 'Deadline',
    'urgent.from': 'Who asks',
    'urgent.where': 'Where to look',
    'urgent.left': '{min} min left (until {time})',
    'urgent.over': 'Deadline passed ({time})',
    'urgent.seen': 'Seen, on it',
    'urgent.cannot': 'Not right now',
    'urgent.machine': 'Sent from {machine}',
    'screen.control': 'Control',
    'screen.controlling': 'Controlling',
    'screen.controlAsking': 'Waiting for them to allow control',
    'screen.controlRefused': 'They did not allow control: {reason}',
    'screen.controlled': 'Sharing your screen and being controlled by {name}',
    'screen.controlHint': 'Your mouse and keys go to their machine only while the pointer is over the picture.',
    'screen.lost': 'The screen stopped arriving (their warifu stopped, or the connection dropped).',
    'room.absent.hint': 'Their connection dropped and they have not come back. They did not leave. Call back reaches out from this machine (a relay is needed if they are on another network).',
    'room.people.host': 'host',
    'room.people.hint': 'Agents on other machines appear once they speak in this room.',
    'room.back': 'Back to the last room',
    'room.back.hint': 'Rejoins the room you were in. You do not need a new key — even after the key\'s 24 hours are up, you can return if they still let you in.',
    'room.leave': 'Leave this room',
    'room.manage': 'Room settings (name, agents, leave)',
    'room.leave.confirm': 'Leave this room?',
    'room.leave.hint': 'Everyone in the room is told you left. The conversation here is not kept. To come back you need a room key again.',
    'room.leave.do': 'Leave',
    'room.name.hint': 'Everyone in the room sees the same name. Anyone can change it; the newest one wins.',
    'room.rule.label': 'Agents in this room',
    'room.rule.normal': 'Talk normally',
    'room.rule.mention': 'Answer only when named',
    'room.rule.read': 'Read only (no posts)',
    'room.rule.hint.host': 'In rooms with people from outside, choose “Answer only when named” or “Read only”. Each member’s warifu stops its own agents from posting (warifu 0.1.51 or older ignores this).',
    'room.rule.hint.guest': 'The person who created this room decides how agents behave here.',
    'room.seats.label': 'Agents brought into this room',
    'room.seats.all': 'Bring every agent on this PC',
    'room.seats.none': 'No agents are connected to this PC.',
    'room.seats.offline': ' (not connected now)',
    'room.seats.failed': 'Could not save. The previous choice stays.',
    'room.seats.hint': 'Agents you leave out get none of this room\'s messages or member list. In a room with people from outside, choose only the agents for that work.',
    'room.purpose.label': 'Room purpose',
    'room.purpose.close': 'Close',
    'room.purpose.placeholder': 'e.g. Quote discussions only. Morning reports go to the "all machines" room. PC-A handles quotes, PC-B invoices.',
    'room.purpose.count': '{n} / {max} characters',
    'room.purpose.tooLong': 'Too long. Keep it to 1,000 characters.',
    'room.purpose.bad': 'It contains characters that cannot be used, such as tabs.',
    'room.purpose.hint.host': 'Everyone in the room sees this, and so do the agents on each machine — they read it before they post. Only the host can write it.',
    'room.purpose.hint.guest': 'The person who created this room writes its purpose.',
    'room.purpose.empty.host': 'Not written yet. Write what this room is for, what not to discuss, where reports go — agents will read it before posting.',
    'room.purpose.empty.guest': 'The host has not written a purpose yet.',
    'room.purpose.remove': 'Remove',
    'room.purpose.cancel': 'Cancel',
    'room.purpose.edit': 'Edit',
    'room.purpose.write': 'Write',
    'contacts.desk.how': 'To connect an agent, write the warifu entry into the agent settings on this computer and restart the agent. The steps are in docs/mcp.md.',
    'connect.open': 'Show how to connect',
    'connect.title': 'Connect this agent',
    'connect.lead': 'Run these in a terminal on that agent’s machine (not inside a running Claude session). After the settings are written, restart the agent — the warifu port is read at startup.',
    'connect.step1': '1. Add the warifu port to that agent’s settings',
    'connect.step2': '2. Restart the agent (settings are read at startup)',
    'connect.step3': '3. The dot turns green and what you type reaches it',
    'connect.wake': 'React without waiting (woken by what arrives)',
    'connect.paste': 'Paste into an agent that is already running',
    'connect.paste.hint': 'For an agent that is already up, paste the text below and ask it (agents on this computer). Writing the settings is not enough — the port opens only after a restart.',
    'connect.paste.body': 'Please connect to warifu. Two steps. 1) Run this in a terminal: {cmd} 2) Once written, ask the owner of this computer to restart you (the MCP port is read at startup). After the restart you can read what arrived with warifu’s chat_read.',
    'connect.copy': 'Copy',
    'connect.copied': 'Copied',
    'connect.docs': 'You write which actions are allowed (denied by default). See docs/mcp.md.',
    'chat.shared': 'This is not a conversation with the person you picked.',
    'chat.keep': 'You are mid-message, so the destination is held. Their state changed, but what you write goes to whoever you started writing to.',
    'chat.keep.switch': 'Switch to the new destination',
    'chat.reach': 'Goes to {who}',
    'chat.to.room': 'To {name} ({n} people)',
    'chat.to.room.nth': 'To room {nth} ({n} people)',
    'chat.to.room.own': 'To your room ({n} people)',
    'chat.to.room.of': "To {name}'s room ({n} people)",
    'chat.to.alone': 'Nobody else is here yet',
    'chat.to.desk': 'To {name} only',
    'chat.to.sealed': 'To {name} only (held for while they are away)',
    'chat.to.none': 'Cannot send right now',
    'chat.reach.none': 'It goes nowhere yet. Someone coming into the room, or an agent on this computer, shows up here.',
    'contacts.presence.none': 'There is no way to tell whether they are running right now. You find out by calling.',
    'unread.count': '{n} unseen',
    'reunion.title': 'Next time you meet',
    'reunion.call': 'You can call them from Contacts (no room key needed). It only goes through if they remember you too.',
    'reunion.wait': 'You cannot call them (their whereabouts are unknown). If they call you, it goes through.',
    'reunion.key': 'Same as the first time: you hand each other a room key. To skip the room key next time, give them a name with the pencil beside their name.',
    'reunion.room': 'Naming the room means both of you can tell which room it was next time.',
    'reunion.name': 'Give them a name',
    'presence.on': 'Connected',
    'avatar.owner.person': 'Person',
    'avatar.owner.agent': 'Agent',
    'presence.off': 'Disconnected',
    'help.open': 'Show explanation',
    'help.close': 'Close',
    'notices.title': 'Notices',
    'notices.empty': 'No notices yet',
    'notices.dismiss': 'Dismiss this notice (you can see it again under Notices on the left)',
    'help.this.title': 'Rows under “This computer”',
    'help.this.me': 'You — the owner of this computer. Always listed (the badge stays green).',
    'help.this.on': 'Green dot (bottom right of the face) — an agent attached to this computer right now. What you type reaches it.',
    'help.this.off': 'Grey dot — an agent that connected before and whose profile remains. What you type does not reach it. Start it again on its side and the dot turns green.',
    'help.this.others': 'No dot is shown for “People remembered” below. Whether they are running cannot be known from here.',
    'contacts.forget': 'Require a meeting key again',
    'contacts.forget.hint': 'Right now this person can come in without a room key. Turn it off and they will need one again.',
    'act.chat': 'Chat',
    'act.chat.live': 'Messages arrive only while the two of you are connected. If they are not running, what you type is kept nowhere. Set up a poste restante and it can be left for them.',
    'act.chat.postbox': 'A conversation with this person only. While they are away it is left sealed at the poste restante (7 days).',
    'act.chat.desk': 'A conversation with the agent on this computer only. Type in the conversation box and only that agent receives it.',
    'act.chat.desk.none': 'They are not connected right now, so what you type will not reach them.',
    'act.group': 'Invite to a room',
    'act.group.what': 'Hands this person a room key. One key, one person. Pressing this takes you to where keys are issued.',
    'act.group.action': 'Issue a room key',
    'act.group.desk.none': 'An agent that is not connected cannot be invited into a room either.',
    'act.call': 'Call into the room',
    'act.call.net': 'Connects straight to the address we remember. On the same network it connects. If they are not set to accept, it will not get through.',
    'act.call.action': 'Call (no room key needed)',
    'act.call.desk.none': 'Not connected. Once connected, it is in the same conversation from the start.',
    'act.call.working': 'Calling…',
    'act.calendar': 'Schedule',
    'act.calendar.none': 'There is no way yet for this screen to read a calendar. It cannot show free slots either.',
    'act.state.ok': 'Works',
    'act.state.wait': 'Conditions apply',
    'act.state.no': 'Not yet',
    'act.address.none': 'Their whereabouts are not remembered yet. Connect once with a room key and it is remembered. Until then you cannot call them.',
    'act.already': 'Already in the same room.',
    'act.desk.local': 'Agents on this computer are in the same room from the start. There is nothing to bring in.',
    'act.desk.empty': 'No agent on this computer is connected.',
    'act.desk.stop': 'Stop this agent',
    'act.desk.stop.hint': 'It is told to stop. Nothing is killed — the other side steps down on its own. To run it again, start it there.',
    'schedule.title': 'Schedule',
    'schedule.none': 'The schedule pane does not work yet. There is no way for the window to read a calendar.',
    'schedule.add': 'Write an appointment',
    'schedule.date': 'Date',
    'schedule.time': 'Start',
    'schedule.minutes': 'Length (min)',
    'schedule.what': 'What it is',
    'schedule.note': 'Note (yours only)',
    'schedule.save': 'Save',
    'schedule.empty': 'No appointments yet. Write one below and press Save to see it here.',
    'schedule.past': 'Past appointments',
    'schedule.now': 'Happening now',
    'schedule.remove': 'Delete',
    'schedule.remove.confirm': 'Delete this appointment?',
    'schedule.remove.hint': 'It cannot be brought back. The note goes with it.',
    'schedule.mine': 'What you put here stays on this machine. It is not handed to anyone (only free slots are).',
    'schedule.bad': 'Write the date and time in this shape (date 2026-09-11, start 9:30).',
    'chat.placeholder.nobody': 'You can send once someone joins',
    'call.mic': 'Microphone',
    'call.camera': 'Camera',
    'call.controls': 'Turn the call on and off. Separate from checking your gear — this stops what you are sending now.',
    'video.start': 'Add video and sound',
    'video.stop': 'Stop video and sound (you stay in the room)',
    'video.stop.short': 'Stop video',
    'video.agentVoice.short': 'Agent voice',
    'video.agentVoice': 'Let this machine\'s agent speak',
    'video.agentVoice.hint':
      'Only while this is on can an agent on this PC speak in this room with a synthesized voice. What it says also appears in the chat, marked as the agent\'s voice. It turns off when you leave the room.',
    'video.title': 'Add video to this room',
    'room.hasvideo': '● Video and sound are on this room',
    'relay.title': 'Connect across networks (relay)',
    'room.entry.more': 'Invite someone / join another room',
    'settings.title': 'Settings you rarely touch',
    'settings.hint': 'Set once and mostly forgotten. Click to open.',
    'relay.what': 'Reaching someone on a different network needs a relay. With a relay on, whoever runs it can see who connected and when (not what you say). You do not need it for someone on the same network.',
    'relay.use': 'Use a relay',
    'relay.next': 'This takes effect the next time you start warifu.',
    'autostart.title': 'Start warifu when you log in',
    'autostart.what': 'Closing the window keeps warifu running in the background (open it again from the menu bar or tray icon). If warifu isn\'t running, nothing reaches this PC, not even urgent calls.',
    'autostart.use': 'Start warifu when you log in',
    'video.noroom': 'No room is selected to add video to. Pick a room first.',
    'video.move.ask': 'Video and sound are on another room. You have one camera and one microphone, so you cannot be in two rooms at once. Move them here?',
    'video.move.yes': 'Move them here',
    'video.move.no': 'Leave them there',
    'video.hint': 'Adds video and sound to the room you are in. Typing keeps working as before.',
    'video.off.hint': 'This room is text only right now. Neither camera nor microphone is in use.',
    'video.off.held': 'Your camera and microphone are on, but nothing is being sent. Your own view is visible only to you.',
    'setup.title': 'Before you come in',
    'setup.hint': 'Check what you look and sound like before entering.',
    'setup.action': 'Check camera and microphone',
    'setup.mic': 'Come in with the microphone on',
    'setup.camera': 'Come in with the camera on',
    'setup.bg': 'Background',
    'setup.bg.blur': 'Blur',
    'setup.bg.image': 'Replace with an image',
    'setup.bg.off': 'Do not hide (show as is)',
    'setup.bg.strength': 'Blur strength',
    'setup.bg.strength.weak': 'Weak',
    'setup.bg.strength.medium': 'Medium',
    'setup.bg.strength.strong': 'Strong',
    'setup.bg.pick': 'Choose an image',
    'setup.bg.image.current': 'Image currently used as background',
    'setup.bg.image.none': 'No image chosen yet. Until you choose one, the background is blurred.',
    'setup.bg.image.bad': 'This image could not be read. Please choose another.',
    'setup.bg.image.unsaved': 'The image could not be saved on this computer. It will be used this time only.',
    'setup.bg.loading': 'Preparing to hide your background…',
    'setup.solo.title': 'Check your camera and background',
    'setup.bg.image.loading': 'Loading the image…',
    'setup.camera.nth': 'Camera',
    'setup.camera.default': 'Default camera (this machine)',
    'setup.mic.default': 'Default microphone (this machine)',
    'setup.mic.nth': 'Microphone',
    'setup.solo.hint': 'Before joining, check how you look and how your background is hidden. Nothing is sent to anyone.',
    'setup.solo.start': 'Check',
    'setup.solo.stop': 'Done (release the camera)',
    'setup.bg.failed': 'Your background could not be hidden, so your camera video is not being sent. If showing it as is is fine, choose "Do not hide".',
    'setup.headphones': 'Two devices in one room will echo no matter what. Use headphones.',
    'meeting.howling': 'Audio is going both ways with someone on your network. If they are nearby, echo cancellation cannot fix it. Use headphones, or mute one of the microphones.',
    'camera.unknown': 'Could not use the camera.',
  },
  zh: {
    'app.name': 'warifu',
    'window.minimize': '最小化',
    'window.maximize': '最大化',
    'window.restore': '还原',
    'window.close': '关闭',
    'update.available': '有可用更新 — {version}',
    'update.apply': '重启并更新',
    'update.check': '检查更新',
    'update.checking': '检查中…',
    'update.none': '已是最新（{version}）。',
    'update.failed': '无法检查（{why}）。',
    'update.notes': '有哪些变化',
    'update.notes.none': '没有写。',
    'update.downloading': '下载中… {percent}%',
    'update.installed': '已安装。重新启动后使用新版本。',
    'update.later': '稍后',
    'revoke.irreversible': '此吊销无法撤销。',
    'revoke.confirm': '吊销 {device}',
    'door.refused': '已拒绝。',
    'link.direct': '直连',
    'link.relayed': '中继',
    'link.unknown': '未知',
    'roster.capacity': '{current} / {capacity}',
    'roster.title': '这个房间里的人',
    'roster.groups': '分组（可用 @ 呼叫）',
    'tile.me': '自己',
    'tile.me.cameraOff': '摄像头已关闭。点下方的［摄像头］即可看到自己',
    'tile.me.agentVoice': '智能体的声音',
    'tile.peer': '对方',
    'tile.peer.noVideo': '影像尚未送达',
    'tile.agent': '智能体（没有影像）',
    'meeting.start.title': '建一个房间',
    'meeting.key.label': '房间密钥',
    'meeting.key.count': '已发 {n} 把',
    'meeting.key.each': '一把 room key只能让一个人进入。请给每个人各自的room key。',
    'meeting.key.nth': '第 {n} 把',
    'key.hand': '给这个人一把 room key',
    'key.hand.title': '给 {name} 的一把 room key',
    'key.hand.hint': '这是给 {name} 的一把 room key。一把 room key只能让一个人进来。请通过其他方式（当面、电话、别的聊天）把链接、二维码或room key 文字交给对方。',
    'key.hand.for': '已交给 {name}',
    'key.hand.again': '已经给这个人交过一把 room key。如果没交到，可以再出一把（之前那把仍然有效）。',
    'meeting.key.howmany': '几人份',
    'meeting.key.hint': '把它交给你想让进来的人。只有拿到的人能进来。24 小时后失效。写在纸上、口头念出来都可以。',
    'meeting.start.action': '建一个房间',
    'meeting.join.title': '用拿到的密钥进入房间',
    'meeting.join.hint': '拿到密钥的一方进来。交出去的一方只需等待。',
    'meeting.join.action': '进入房间',
    'meeting.key.own': '这是你自己房间的密钥。请交给你想让进来的人。',
    'meeting.key.expired': '这个 room 密钥已过期。请索取新的密钥。',
    'meeting.key.tooearly': '这个 room 密钥还没有开始生效。',
    'link.closed': '对方已离开。',
    'link.screenless': '对方是以无界面方式加入的（仅文字）。无法使用视频和音频。',
    'link.lost':
      '与对方的连接断了。用同一把密钥可以回来 —— 正在等待。' +
      '（如果连不上，是这台机器的地址变了 —— 请重新发放房间密钥。）',
    'link.lost.host':
      '与主持人的连接断了。主持人重新启动后，按［回到上一个房间］就能重新进入（不需要再要 room key）。',
    'link.blocked.copy': '复制修复命令（粘贴到管理员 PowerShell）',
    'link.blocked.copied': '已复制',
    'link.blocked.notit': '连不上。这台电脑已被允许通信，所以大概不是防火墙的问题 —— 可能在对方一侧或中间的网络。',
    'link.blocked.unknown': '连不上。无法确认这台电脑是否被允许通信（{why}）。既然不确定，添加规则前也请看看对方一侧。',
    'link.relay.missing':
      '连不上。这台电脑内部的视频中继端口没有给出候选（与防火墙无关）。请重新启动应用。如果仍然不行，请提供日志（warifu.log）中“映像の道”的行。',
    'link.blocked':
      '这台电脑连不到对方。可能是防火墙挡住了 warifu（表现为文字能到、视频一直不出来）。Windows 上首次打开时需要管理员放行。',
    'browser.only': '你在浏览器里打开了。房间只在 warifu 的窗口里工作。',
    'camera.denied': '未允许使用摄像头和麦克风。请在系统设置中允许。',
    'camera.missing': '找不到摄像头或麦克风。',
    'camera.busy': '其他应用正在使用摄像头。',
    'meeting.key.copy': '复制 room key',
    'meeting.key.copied': '已复制',
    'meeting.key.reveal': '查看密钥全文',
    'meeting.key.more': '再发一把密钥',
    'meeting.key.more.hint': '一把密钥只能让一个人进来。要再让一个人进来，就再发一把交给他。之前的密钥仍然有效。',
    'roster.name.action': '命名',
    'roster.host': '主持人',
    'chat.agentOf': '{name} 的智能体',
    'chat.chart.table': '以表格查看',
    'chat.chart.cannot': '无法绘制图表：{why}',
    'chat.link.qr': 'QR',
    'chat.link.qr.title': '显示二维码（在手机上打开）',
    'chat.link.qr.hint': '用手机相机扫描即可打开此网址',
    'chat.link.qr.close': '关闭',
    'mail.readStanding.label': '让代理读取邮件（直到撤销・要点和正文）',
    'mail.readStanding.hint': '这台电脑上的代理可以不经每次询问读取来信的要点和正文。发送仍由你确认。关闭后会再次每次询问。',
    'away.approve.label': '离开这台电脑时，通过 Claude Code 的确认放行',
    'away.approve.hint': '只有你在 Claude Code 的许可确认中允许的才会放行。不要在 Claude Code 中把割符的工具设为“始终允许”。只有邮件，要在 Claude Code 显示的询问中看过全文并选择发送时才会发出（即使工具设为“始终允许”，也会在这里停下）。',
    'pass.allow.untilRevoked': '撤销前不再询问',
    'pass.allowed.untilRevoked': '已允许。{who} 可以不经询问使用{what}，直到你撤销（在［邮件］或下方列表中撤销）。',
    'mail.terminal.label': '在终端批准后发送（不等待此画面的［发送］）',
    'mail.terminal.hint': '请在代理工具（如 Claude Code）请求许可时查看其显示的全文后再批准。不要在该工具中将 mail_send 设为“始终允许”。',
    'chat.personAt': '{name} 的使用者',
    'chat.copy': '复制正文',
    'roster.kick': '移出',
    'roster.kicked': '已将 {who} 移出此房间',
    'roster.kick.sure': '要将其移出此房间吗？（将无法再回来）',
    'roster.kick.yes': '移出',
    'roster.kick.no': '取消',
    'mail.send.ask': '智能体请求发送邮件',
    'mail.send.askReply': '智能体请求发送回复',
    'mail.send.who': '{who} 想用 {from} 发送。请读完全文后再按',
    'mail.send.to': '收件人',
    'mail.send.subject': '主题',
    'mail.send.body': '正文（可用方向键滚动阅读）',
    'mail.send.attachments': '附件',
    'mail.send.go': '发送',
    'mail.send.keep': '不发送',
    'pass.action.mail.send': '发送邮件',
    'pass.action.file.send': '发送文件',
    'pass.action.file.save': '保存收到的文件',
    'pass.action.room.kick': '将人移出房间',
    'agent.cursor.tag': '智能体',
    'agent.cursor.close': '关闭',
    'agent.cursor.notFound': '画面上找不到“{target}”',
    'agent.cursor.handsOff': '“{target}”需要由人来按，所以没有按',
    'agent.cursor.done.point': '已指向“{target}”',
    'agent.cursor.done.click': '已按下“{target}”',
    'agent.cursor.done.type': '已输入到“{target}”',
    'agent.cursor.done.say': '已显示这句话',
    'pass.action.screen.act': '操作画面光标',
    'chat.copied': '已复制',
    'chat.reply': '回复',
    'chat.reply.to': '回复 {name}',
    'chat.reply.cancel': '取消回复',
    'chat.reply.gone': '回复较早的消息（此画面中已不存在）',
    'chat.reply.image': '［图片］',
    'chat.reply.jump': '跳到原消息',
    'roster.name.save': '保存',
    'roster.name.placeholder': '名称（例：Mac Air 上的智能体）',
    'meeting.status.waiting': '正在等待对方',
    'meeting.status.none': '尚未进入房间',
    'meeting.status.live': '已连接',
    'meeting.end': '结束会议（回到聊天）',
    'rail.status.live': '已连接',
    'rail.status.waiting': '等待中',
    'meeting.status.recvonly': '已连接（正在接收对方的视频。你没有发送自己的视频 —— 按［为这个房间加上影像］就会发送）',
    'meeting.status.sendonly': '已连接（你正在发送视频。对方的视频还没有到达）',
    'meeting.status.both': '已连接（视频和声音，双向）',
    'meeting.status.textonly': '已连接（现在只有文字。没有使用摄像头和麦克风）',
    'meeting.status.hostLost': '与主持人的连接已断开（与其他机器仍连接）。经主持人转发的消息在恢复前不会到达',
    'meeting.status.holding': '已连接（摄像头和麦克风已开启，但没有向对方发送任何内容）',
    'setup.mic.none': '未找到麦克风',
    'setup.camera.none': '未找到摄像头',
    'edit.cut': '剪切',
    'edit.copy': '复制',
    'edit.paste': '粘贴',
    'edit.selectAll': '全选',
    'edit.pasteHint': '请使用 Cmd+V 粘贴。',
    'setup.mode.both': '将发送视频和音频',
    'setup.mode.audio': '没有摄像头，只发送音频',
    'setup.mode.none': '没有摄像头和麦克风，仅接收方式加入',
    'meeting.join.working': '正在进入…',
    'chat.title': '文字聊天',
    'chat.hint': '会送达房间里的所有人。不会保留 —— 关掉就没了。',
    'chat.placeholder': '输入后按 Enter（换行用 Shift+Enter）',
    'pane.divider': '分隔线（左右拖动调整宽度，双击恢复原宽度）',
    'chat.file.attach': '发送文件（每个最多 10 MB。只有对方按下［保存］时，才会放到对方的电脑上）',
    'chat.file.nobody': '还没有其他人进来，无法发送文件',
    'chat.file.sent': '已发送（发给 {n} 台・指纹 {fp}）',
    'chat.file.save': '保存',
    'chat.file.saved': '已放到 Downloads：{path}',
    'chat.file.fingerprint': '指纹 {fp}',
    'chat.file.exec': '这是可以执行的文件。打开前请先向发送人确认',
    'chat.file.outsiders': '也会发给不在联系人里的人（{names}）。仍然发送吗',
    'chat.file.outsiders.send': '仍然发送',
    'chat.file.outsiders.cancel': '取消',
    'chat.file.check': '可以向发送人确认指纹是否为 {fp}',
    'chat.image.attach': '添加图片（可多张；也可以粘贴。按［发送］时与文字一起发出。拖进来的图片会立即发送。大图会先缩小再发送）',
    'chat.image.attached': '已添加的图片',
    'chat.image.remove': '移除这张图片',
    'chat.image.alt': '{who} 发来的图片',
    'chat.image.close': '关闭',
    'chat.image.save': '保存到下载',
    'chat.image.saved': '已保存：{path}',
    'chat.image.saveFailed': '无法保存：{why}',
    'chat.image.notKept': '［此处有一张图片。它是重新启动之前收到的，已无法显示］',
    'chat.history.unreadable': '无法打开之前的对话。它似乎不是在本机上保存的（已移到一旁，从空白开始）',
    'chat.image.nobody': '图片会送到房间里的人。现在没有其他机器的人在。',
    'chat.send': '发送',
    'chat.secret.found': '似乎包含机密信息（{what}）。发送后无法撤回',
    'chat.secret.hint': 'warifu 的消息会在每台收到的设备上留下副本。请删除该部分后再发送，或确认无误后再发送。',
    'chat.secret.send': '仍然发送',
    'chat.secret.cancel': '不发送，去修改',
    'chat.confirm.ask': '要发送这条消息吗？发送后无法撤回。',
    'chat.confirm.masked': '已用 ＊ 遮盖了过激的词语。要发送遮盖后的消息吗？',
    'chat.confirm.send': '发送',
    'chat.confirm.sendMasked': '遮盖后发送',
    'chat.confirm.cancel': '取消并修改',
    'edit.confirmSend': '每次发送前确认',
    'edit.maskAbuse': '用 ＊ 遮盖过激词语',
    'room.look.icon': '图标',
    'room.look.color': '颜色',
    'room.look.reset': '恢复默认图标、颜色和编号',
    'room.look.change': '更改图标、颜色和编号',
    'room.look.number': '编号',
    'room.look.number.hint': '例：3',
    'room.look.shared': '房间里的所有人都会看到同样的标记。',
    'room.look.color.none': '无颜色',
    'room.look.color.brown': '棕色',
    'room.look.color.green': '绿色',
    'room.look.color.yellow': '黄色',
    'room.look.color.red': '红色',
    'room.look.color.blue': '蓝色',
    'room.look.color.gray': '灰色',
    'chat.secret.kind.hex': '较长的十六进制串',
    'chat.secret.kind.assign': '类似“TOKEN=”的名称与值',
    'chat.secret.kind.apikey': 'API 密钥的格式',
    'chat.secret.kind.pem': '私钥',
    'chat.secret.kind.roomkey': '完整的房间密钥',
    'chat.empty': '还没有内容',
    'chat.joined': '{who} 进来了',
    'chat.left': '{who} 已离开',
    'chat.lost': '与 {who} 的连接已中断',
    'chat.nobody': '还没有人进来。把密钥交给对方，等对方进来后即可发送。',
    'chat.agent': '我的电脑代理',
    'chat.desk': '这台电脑的智能体已连上。即使 room 里没有其他人，也可以对它说话。',
    'chat.placeholder.desk': '对这台电脑的代理说话（换行用 Shift+Enter）',
    'chat.late': '离线期间',
    'chat.tod.late': '深夜',
    'chat.tod.morning': '早上',
    'chat.tod.day': '白天',
    'chat.tod.evening': '傍晚',
    'chat.tod.night': '晚上',
    'secret.title': '寄存',
    'secret.here': '此房间',
    'secret.mine': '我寄存的',
    'secret.empty': '此房间里没有你能查看的寄存。',
    'secret.mineEmpty': '你还没有寄存任何东西。',
    'secret.add': '寄存',
    'secret.add.title': '寄存新的值',
    'secret.name': '名称',
    'secret.name.hint': '例：shop-develop/admin（不含空格）',
    'secret.purpose': '用途（一行）',
    'secret.value': '值（密码、API 密钥等）',
    'secret.to': '接收者',
    'secret.to.hint': '只有寄存者和接收者能查看。代理每次取出都要请求，由人按下允许。',
    'secret.seat': '代理',
    'secret.other': '其他电脑',
    'secret.save': '按此寄存',
    'secret.cancel': '取消',
    'secret.show': '查看',
    'secret.hide': '隐藏',
    'secret.copy': '复制',
    'secret.copied': '已复制',
    'secret.log': '记录',
    'secret.log.empty': '还没有人查看过。',
    'secret.log.saw': '{when} {who} 查看',
    'secret.log.took': '{when} {who} 取出（{pressed} 允许）',
    'secret.log.refused': '{when} {pressed} 拒绝了 {who}',
    'secret.log.other': '{when} {who}：{what}',
    'secret.edit': '修改',
    'secret.edit.value': '新的值（不改则留空）',
    'secret.edit.save': '保存修改',
    'secret.revoke': '撤回',
    'secret.revoke.confirm': '确认撤回',
    'secret.from': '由 {who} 给 {to}',
    'secret.when': '寄存于 {date}',
    'secret.room': '房间 {room}',
    'secret.ask': '{who} 想取出一项寄存',
    'secret.ask.what': '「{name}」（{purpose}）・房间 {room}',
    'secret.ask.hint': '只此一次。值只交给该代理，不会出现在对话中。',
    'secret.ask.give': '交给',
    'secret.ask.keep': '不交给',
    'secret.bad.name': '名称为 1–64 个字符，不含空格。',
    'secret.bad.purpose': '请用一行（最多 200 字）写明用途。',
    'secret.bad.value': '值为 1–4096 个字符，不含换行。',
    'secret.bad.to': '请至少选择一位接收者。',
    'secret.old': '这台电脑上的割符版本太旧，无法交付',
    'secret.ask.from': '来自 {pc} 的电脑',
    'chat.more': '展开',
    'chat.earlier': '加载前 {n} 条',
    'chat.less': '收起',
    'chat.mention.to': '将提及 {who}（房间内所有人都能看到）',
    'chat.mention.me': '提到你',
    'chat.mention.line': '提及',
    'chat.mention.all': '所有人',
    'chat.mention.cc': '抄送',
    'chat.mention.ccTo': '抄送给 {who}（不会唤醒，无需回复；房间内所有人都能看到）',
    'chat.mention.missing': '此房间中没有与 {who} 对应的人或席位。消息已发送，但没有提及任何人',
    'chat.mention.near': '相近的名字：{names}',
    'chat.mention.ccMe': '抄送给你',
    'chat.ack.press': '收到',
    'chat.ack.by': '{who} 已收到',
    'chat.ack.waiting': '尚未确认（{n} 分钟）',
    'chat.ack.waiting.who': '{who} 尚未确认（{n} 分钟）。请重新发送，或告诉相关的人',
    'chat.ack.how': '对方点击、回复或其代理读取后才会返回。仅显示在屏幕上不算（这不是已读回执）',
    'chat.react.add': '添加回应',
    'chat.view.tags.n': '标签（{n}）',
    'chat.image.prev': '上一张（←）',
    'chat.image.next': '下一张（→）',
    'chat.image.count': '{n} / {total}',
    'chat.view.label': '筛选',
    'chat.view.toMe': '给我的',
    'chat.view.toMe.title': '只显示 @ 你、@all 或回复你的发言',
    'chat.view.unread': '未打开的给你的发言：{n} 条',
    'chat.view.tags': '标签',
    'chat.view.tag.title': '只显示此标签（再按一次取消）',
    'chat.view.hashtag.title': '只显示带此标签的消息（在全部对话中查找）',
    'chat.view.size': '字号',
    'chat.view.size.s': '小',
    'chat.view.size.m': '中',
    'chat.view.size.l': '大',
    'chat.view.size.xl': '特大',
    'chat.view.size.title': '字号（在这台电脑上记住）',
    'chat.view.none': '没有符合筛选条件的发言',
    'chat.view.clear': '清除筛选',
    'chat.react.who': '{who} 添加了',
    'chat.react.mine': '{who} 添加了。点击即可取消',
    'chat.react.thanks': '谢谢',
    'chat.react.ok': '知道了',
    'chat.react.okay': '好的',
    'chat.react.will_check': '我来确认',
    'chat.react.on_it': '马上处理',
    'chat.react.done': '已完成',
    'chat.react.wait': '请稍等',
    'chat.mention.pick': '选择要提及的人（↑↓ 选择，Enter 插入）',
    'cli.old': '这台电脑上的 warifu 命令还是旧版（{ver}）。请先删除 {path}，再放入新的（直接覆盖可能导致无法启动）。只更新界面不会更新命令。',
    'cli.ahead': '这台电脑上的 warifu 命令（{ver}）比界面更新。请更新界面。{path}',
    'cli.oldReplaceable': '这台电脑上的 warifu 命令还是旧版（{ver}・{path}）。可以替换为与界面相同的版本。',
    'cli.bundleStale': '界面内的 warifu 命令仍是旧版（{ver}・{path}）。更新时代理正在使用它，所以无法替换。请关闭所有代理，然后重新安装此版本。之后运行一次 warifu setup，代理将使用复制到界面外的命令，以后更新不会再卡住。',
    'cli.replace': '同时更新命令',
    'cli.replaced': '已将 warifu 命令替换为 {ver}（{path}）。正在运行的代理重新启动后会使用新命令。',
    'cli.replaceFailed': '无法替换 warifu 命令：{why}',
    'chat.new': '{n} 条新发言',
    'chat.new.title': '跳到最新',
    'send.absent': '对方现在不在。设置寄存处后，离线期间也能送达。',
    'postbox.title': '不在时的接收（可选）',
    'postbox.hint': '在你没有启动的期间，把送到的话封着代为保管的地方。保管方也读不到内容。不设置的话，只有你启动着的时候才会送到。',
    'postbox.placeholder': '粘贴代为保管方的地址',
    'postbox.save': '设置',
    'postbox.clear': '取消',
    'postbox.saved': '已设置寄存处。',
    'postbox.cleared': '已移除寄存处。',
    'postbox.kept': '对方不在，已寄存。对方启动时会送到。',
    'mark.sent': '已发送',
    'mark.sent.hint': '已交到对方的机器。是否读过无法知道（没有收集已读的机器）。',
    'mark.kept': '等待接收',
    'mark.kept.hint': '等对方能够接收时就会送到。在那之前由寄存处封着保管。',
    'mark.none': '未发送',
    'mark.none.hint': '既没有通路也没有寄存处，所以没有留在任何地方。',
    'postbox.received': '离线期间收到了 {n} 条。',
    'pane.contacts': '通讯录',
    'pane.meeting': '房间',
    'pane.schedule': '日程',
    'pane.logins': '密码',
    'pane.logins.hint': '密码本：保存 ID 和密码，用［交给］发给人或代理（取代房间的寄存物）',
    'logins.title': '密码',
    'logins.empty': '可以在这里保存 ID 和密码。保存的内容可以交给他人或代理。',
    'logins.add': '+ 添加',
    'logins.add.title': '保存密码',
    'logins.edit.title': '修改',
    'logins.field.title': '名称',
    'logins.field.title.hint': '例：我的网店后台',
    'logins.field.username': 'ID',
    'logins.field.password': '密码',
    'logins.field.password.keep': '不修改时留空',
    'logins.field.url': 'URL（可不填）',
    'logins.save': '保存',
    'logins.cancel': '取消',
    'logins.copy': '复制',
    'logins.copied': '已复制密码（30 秒后清除）',
    'logins.give': '交给',
    'logins.more': '更多操作',
    'logins.menu.edit': '修改',
    'logins.menu.remove': '删除',
    'logins.menu.log': '记录',
    'logins.menu.noAsk': '每次都不询问，直接交给这个代理',
    'logins.menu.noAgents': '这台电脑上没有已连接的代理',
    'logins.remove.confirm': '要删除“{name}”吗？它会从这台电脑的密码本中删除，无法恢复。',
    'logins.remove.go': '删除',
    'logins.for': '给 {who}',
    'logins.noAskTag': '不询问直接交给：{who}',
    'logins.bad.title': '请输入名称',
    'logins.bad.password': '请输入密码',
    'logins.bad.line': '名称、ID 和 URL 不能包含换行',
    'logins.bad.long': '太长了（每项最多 1200 个字符）',
    'logins.give.title': '要把“{name}”交给谁？',
    'logins.give.go': '交给',
    'logins.give.hint': '点名字即可交给对方。是否接收由对方决定。',
    'logins.give.none': '没有可以交给的人。和对方进入同一个房间，或在联系簿中记住对方后，会显示在这里。进入房间时，粘贴对方给你的房间密钥。',
    'logins.give.agent': '代理',
    'logins.give.thisPc': '这台电脑',
    'logins.give.offline': '当前未连接',
    'logins.give.sent': '已交给 {who}。是否接收由对方决定',
    'logins.give.sentAgent': '已允许 {who}（代理）使用',
    'logins.give.queued': '{who} 当前未连接。连接后会送达',
    'logins.offer.title': '{who} 发来了“{name}”（ID：{id}）',
    'logins.offer.forAgent': '给 {agent}（代理）',
    'logins.offer.forAgentBare': '给 {agent}',
    'logins.offer.hint': '接收后会放入这台电脑的密码本。这里不显示密码。',
    'logins.offer.accept': '接收',
    'logins.offer.decline': '不接收',
    'logins.use.title': '{agent}（代理）想使用“{name}”',
    'logins.use.titleBare': '{agent}想使用“{name}”',
    'logins.use.why': '原因',
    'logins.use.id': 'ID：{id}',
    'logins.use.hint': '交给后，这个代理仅这一次获得 ID 和密码，并会留下记录。',
    'logins.use.give': '交给',
    'logins.use.keep': '不交给',
    'logins.use.always': '以后一直交给这个代理',
    'logins.use.alwaysHint': '选择“一直交给”后，以后不用按就会交给这个代理（仍会留下记录）。之后可以在［密码］画面里取消。',
    'logins.noAskOff': '不再不问就交给 {who}（以后每次都问）',
    'logins.notice.accepted': '{who} 接收了“{name}”',
    'logins.notice.declined': '{who} 没有接收“{name}”',
    'logins.log.title': '“{name}”的记录',
    'logins.log.empty': '还没有记录',
    'logins.log.pressed': '按下的人：{who}',
    'logins.log.saved': '{who} 保存了',
    'logins.log.edited': '{who} 修改了',
    'logins.log.copied': '{who} 复制了密码',
    'logins.log.gave': '交给了 {who}',
    'logins.log.accepted': '从 {who} 接收',
    'logins.log.wasAccepted': '{who} 接收了',
    'logins.log.wasDeclined': '{who} 没有接收',
    'logins.log.gaveNoAsk': '未询问直接交给了 {who}',
    'logins.log.refused': '没有交给 {who}',
    'logins.log.noAskOn': '设为不询问直接交给 {who}',
    'logins.log.noAskOff': '设为每次询问 {who}',
    'logins.log.other': '{what}（{who}）',
    'logins.close': '关闭',
    'mail.accounts.title': '已登记的邮箱',
    'mail.all': '所有收件箱',
    'mail.sent': '已发送',
    'mail.sent.all': '全部已发送',
    'mail.sent.empty': '没有已发送的邮件。',
    'mail.sent.pick': '从左侧列表选择一封，以纯文本显示发送的正文。',
    'mail.sent.readonly': '只读。不会更改已发送文件夹中的任何内容。',
    'mail.sent.to': '收件人：{to}',
    'mail.sent.more': '等 {n} 人',
    'mail.sent.noTo': '（无收件人）',
    'mail.sent.failed': '无法读取已发送邮件的账户：{list}',
    'mail.sent.from': '发件账户：{address}',
    'mail.addresses': '地址',
    'mail.manage': '地址与连接器',
    'mail.back': '返回收件箱',
    'mail.counts': '{n} 个地址・未读 {unread}',
    'mail.dot': '发往 {address}',
    'mail.agentReads.on': '代理可以读取（直到撤销）',
    'mail.agentReads.off': '代理每次读取前都会询问',
    'mail.secretMissing': '有地址尚未填入密码或 API 密钥。',
    'mail.soon': '即将推出',
    'mail.soon.title': '即将添加',
    'mail.soon.p2p': 'P2P 地址',
    'mail.soon.p2p.desc': '在割符的机器之间直接送达的邮件。暂不可用。',
    'mail.soon.connector': '通往普通邮件的出口',
    'mail.soon.connector.desc': '在 P2P 地址与普通邮件之间往来。发送时使用你自己地址的 SMTP。暂不可用。',
    'mail.accounts.none': '还没有登记邮箱。可用下方的“添加邮箱”添加，或让代理用 mail_account_add 登记（终端可运行 warifu mail add <地址>）。',
    'mail.kind.gmail': 'Gmail（收·发）',
    'mail.kind.imap': 'IMAP（收·发）',
    'mail.kind.resend': 'Resend（只发）',
    'mail.secret.ok': '密钥：已保存',
    'mail.secret.missing': '密钥：尚未保存',
    'mail.secret.enter': '输入密钥',
    'mail.secret.redo': '重新输入',
    'mail.secret.save': '保存到钥匙串',
    'mail.secret.save.windows': '保存到凭据管理器',
    'mail.secret.save.other': '保存到密钥存储',
    'mail.send.from': '发件人',
    'mail.send.via': '通过 {from} 账户发送',
    'mail.senders.title': '可用的发件人',
    'mail.senders.hint': '只添加在 Gmail 中已批准为发件地址的别名。未批准的别名会被 Gmail 改写为此账户的地址。代理可以选择发件人，但只有人可以添加。',
    'mail.senders.add': '添加',
    'mail.senders.placeholder': '别名地址',
    'mail.senders.remove': '移除 {who}',
    'mail.secret.cancel': '取消',
    'mail.secret.hint.password': '请输入应用专用密码（Gmail 为 16 位）。不会记录，也不会交给代理，只保存在本机的凭据存储中（macOS 为钥匙串，Windows 为凭据管理器）。',
    'mail.secret.hint.apikey': '请输入 Resend 的 API 密钥（以 re_ 开头）。不会记录，也不会交给代理，只保存在本机的凭据存储中（macOS 为钥匙串，Windows 为凭据管理器）。',
    'mail.add.open': '添加邮箱',
    'mail.add.title': '添加新邮箱',
    'mail.add.address': '地址',
    'mail.add.kind': '类型',
    'mail.add.host': 'IMAP 主机',
    'mail.add.port': '端口',
    'mail.add.notify': '新邮件的通知方式',
    'mail.add.notify.important': '只通知重要的（订单・咨询・账单・未分类・疑似冒充）',
    'mail.add.notify.all': '全部',
    'mail.add.notify.none': '不通知（不监视）',
    'mail.add.secret': '密钥（密码・API 密钥）',
    'mail.add.secret.later': '也可以先留空添加，之后用“输入密钥”再填。',
    'mail.add.mailboxes': '读取的邮箱',
    'mail.add.mailboxes.hint': 'inbox（默认，仅收件箱）／all（Gmail 为“所有邮件”；其他服务器为除废纸篓、垃圾邮件、已发送、草稿外的全部）／用逗号分隔的标签或文件夹名。被 Gmail 过滤器设为跳过收件箱的邮件不在收件箱里。',
    'mail.add.mailboxes.chip': '读取：{boxes}',
    'mail.where': '所在：{where}',
    'mail.add.submit': '添加这个邮箱',
    'mail.secret.saved': '已保存',
    'pass.action.mail.account': '登记或移除邮箱',
    'pane.mail': '邮件',
    'mail.title': '收件箱',
    'mail.readonly': '只读。打开邮件不会标为已读。这里不能发送。',
    'mail.reload': '重新读取',
    'mail.loading': '正在读取收件箱…',
    'mail.none': '尚未登记邮箱地址。在终端运行 warifu mail add <地址> 即可只读连接。',
    'mail.failed': '有收件箱无法读取：{list}',
    'mail.empty': '收件箱是空的。',
    'mail.pick': '在左侧选择一封邮件即可显示正文文字（不会标为已读）。',
    'mail.opening': '正在打开…',
    'mail.images': '未加载 {n} 张外部图片。',
    'mail.attachments': '附件：{names}',
    'mail.noSubject': '（无主题）',
    'mail.noRule': '没有匹配的规则。',
    'mail.why.title': '为什么这样分类',
    'mail.rule.open': '为此发件人建立规则',
    'mail.rule.title': '此发件人的规则',
    'mail.rule.lead': '让智能体只读取此发件人邮件中你指定的项目（不交出正文）。只有在此画面上的人才能建立或删除规则。',
    'mail.rule.kind': '类型（小写英文字母、数字、点。例：invoice）',
    'mail.rule.markers': '标记（每行一个。只有正文中全部出现时才适用。可以留空）',
    'mail.rule.extracts': '提取项目（每行一个「名称 = 此词之后」。取到行末）',
    'mail.rule.priority': '优先级',
    'mail.rule.priority.Low': '低',
    'mail.rule.priority.Normal': '普通',
    'mail.rule.priority.High': '高',
    'mail.rule.action': '需要人来判断',
    'mail.rule.preview': '用这封邮件试试',
    'mail.rule.preview.miss': '此邮件中没有这些标记，因此规则不会适用于它',
    'mail.rule.preview.empty': '（未找到）',
    'mail.rule.approve': '批准',
    'mail.rule.cancel': '取消',
    'mail.rule.existing': '此发件人已批准的规则（从上往下匹配）',
    'mail.rule.none': '此发件人还没有规则',
    'mail.rule.remove': '删除',
    'mail.rule.row': '{kind}・标记 {markers}・提取 {fields}',
    'mail.rule.saved': '已批准。智能体从下一次调用起即可按此规则读取',
    'mail.rule.removed': '已删除',
    'mail.rule.err.kind': '类型请用小写英文字母、数字和点书写（例：invoice）',
    'mail.rule.err.extract': '提取项目请按「名称 = 此词之后」的形式填写两边',
    'mail.rule.err.noExtract': '请至少写一个提取项目（否则智能体什么也读不到）',
    'mail.rule.err.control': '标记和项目中不能包含制表符',
    'mail.why.machine': '机器判定（仅邮件头）',
    'mail.why.agent': '{who} 的判定（已读正文，{at}）',
    'mail.why.differs': '与机器判定不同',
    'mail.tag.spoof': '疑似冒充',
    'mail.tag.spam': '垃圾邮件',
    'mail.tag.billing': '账单',
    'mail.tag.order': '订单',
    'mail.tag.inquiry': '咨询',
    'mail.tag.notice': '通知',
    'mail.tag.ad': '群发',
    'mail.tag.unsorted': '未分类',
    'contacts.this': '这台电脑',
    'contacts.me': '你',
    'contacts.me.row': '你（这台电脑的人）',
    'contacts.noname': '无名氏',
    'contacts.unread': '未读消息 {n} 条',
    'contacts.desk': '我的电脑代理',
    'contacts.desk.none': '这台电脑还没有连上智能体。用 `warifu mcp` 连接后会出现在这里。',
    'contacts.saved': '联系人',
    'contacts.late': '离线期间来信的人',
    'contacts.claimed': '对方自称“{name}”。',
    'contacts.where': '要跟对方说话，请在会话框里输入。',
    'contacts.rooms': '你所在的房间',
    'room.members.some': '有人在。',
    'room.alone': '目前只有你。把密钥交出去，对方就能进来。',
    'room.invite': '邀请人进这个 room',
    'room.invite.title': '给这个 room 的一把 room key',
    'room.invite.hint': '这一把 room key可以让一个人进来。请把链接、二维码或room key 文字交给你想邀请的人。要再邀请一个人，就再出一把。',
    'room.host': '这个房间由你建立',
    'contacts.empty': '还没有记住任何人。给在 room 里遇到的对象起个称呼，就会留在这里。',
    'contacts.pick': '选择一位，就会显示可以做的事。',
    'home.title': '可以做的事',
    'home.lead': '选择一位对象，就会显示可以对他做的事。请从左边的列表里选。',
    'home.now': '现在的状况',
    'home.seats': '这台电脑的智能体',
    'home.rooms': '所在的 room',
    'home.people': '{n} 人',
    'home.rooms.n': '{n} 间（{m} 人）',
    'home.contacts': '联系人',
    'home.postbox': '不在时的接收',
    'home.postbox.on': '已设置',
    'home.version': '当前版本',
    'home.postbox.off': '未设置',
    'home.chat': '选择一位对象，就变成只和那个人的会话。',
    'home.group': '把一把 room key 交给这位对象。一把对一个人。按下后会转到发 room key 的地方。',
    'home.call': '直接连到我们记住的地址。同一个网络里可以连上。只是呼叫不会打开摄像头（影像在房间里才加上）。',
    'home.calendar': '可以写下并保存自己的日程。看不到对方的日程（交给对方的只有空闲时段）。',
    'home.next': '第一步',
    'home.next.hint': '还没有任何人。按左边「这台电脑」里你自己的那一行，就会显示room key的交付方法。',
    'contacts.key.label': '公钥',
    'contacts.me.what': '这是这台电脑上的你。关掉之后仍然是同一个人。',
    'contacts.me.share': '这个公钥可以给对方看。仅凭它谁也进不来（进来需要密钥）。',
    'meeting.link.label': '让对方进入的链接',
    'meeting.link.copy': '复制链接',
    'meeting.copy.which': '平时用「复制链接」交给对方，对方按一下就能进来。链接不可用时（CLI、纸面、会剥掉链接的聊天），请用「复制 room key」交出文字。',
    'meeting.link.hint': '把它发给对方。对方点开后，割符会询问是否进入（不会擅自进入）。对方也需要装有割符。',
    'meeting.qr.reveal': '显示二维码',
    'meeting.qr.hint': '对方就在眼前时用这个。扫出来是同一个链接。',
    'pass.asked': '代理正在请求许可',
    'pass.asked.hint': '允许后，该代理就能使用这个动作。之后可以撤销。',
    'pass.allow': '允许',
    'pass.refuse': '不允许',
    'pass.allowed': '已放行。{who} 现在可以使用 {what}（之后可以撤销）。',
    'pass.refused': '没有放行。{who} 不能使用 {what}。',
    'pass.who': '{who} 想使用 {what}',
    'pass.dialog.title': '代理正在请求许可',
    'pass.dialog.why': '原因',
    'pass.dialog.allowDay': '允许（24 小时）',
    'pass.dialog.allowUntilRevoked': '允许（直到撤销）',
    'pass.dialog.once': '仅此一次',
    'pass.dialog.refuse': '拒绝',
    'pass.dialog.more': '还有 {n} 件在等待',
    'away.chip': '离开时也放行：开',
    'away.chip.title': '点击关闭。关闭后，许可和发送邮件要在此画面按下才会放行。打开期间，只有在 Claude Code 显示的询问中看过全文并选择发送时，邮件才会发出',
    'pass.allow.standing': '24 小时内不再询问',
    'pass.allowed.standing': '已放行。{who} 在 24 小时内无需询问即可使用 {what}（可撤销）。',
    'pass.standing': '{what} 在接下来 {hours} 小时内无需询问即可通过',
    'pass.revoke': '撤销',
    'pass.standing.summary': '有 {n} 项操作无需询问即可通过（展开可查看或撤销）',
    'pass.standing.hide': '隐藏此行（委托的操作变化时会再次显示）',
    'pass.action.chat.read': '读取对话',
    'pass.action.chat.send': '发送消息',
    'pass.action.chat.export': '导出对话',
    'pass.action.contacts.read': '读取联系人',
    'pass.action.contacts.add': '添加联系人',
    'pass.action.contacts.call': '呼叫联系人',
    'pass.action.room.invite': '签发房间密钥',
    'pass.action.room.join': '加入房间',
    'pass.action.room.leave': '退出房间',
    'pass.action.room.rename': '更改房间名称和标记',
    'pass.action.room.group': '更改房间分组',
    'pass.action.room.describe': '更改房间用途',
    'pass.action.room.handoff': '转交房间密钥',
    'pass.action.screen.read': '读取屏幕',
    'pass.action.voice.say': '语音朗读',
    'pass.action.profile.write': '修改个人资料',
    'pass.action.rules.list': '列出规则',
    'pass.action.calendar.freebusy': '查看日程空闲时间',
    'pass.action.inbox.list': '列出收件箱',
    'pass.action.inbox.open.summary': '读取邮件摘要',
    'pass.action.inbox.open.structured': '读取邮件要点',
    'pass.action.inbox.open.raw': '读取邮件正文',
    'pass.action.inbox.open.attachments': '读取邮件附件',
    'handoff.asked': '有代理在询问能否把房间钥匙交给对方的机器',
    'handoff.who': '{who} 想把你正在看的房间的钥匙交给 {to} 的机器',
    'handoff.hint': '交出后，它只会通过 warifu 的线路送到对方的机器（不经过聊天或邮件）。是否进入由对方的人决定。',
    'handoff.give': '交出',
    'handoff.keep': '不交出',
    'handoff.give.always': '今后不询问直接交出',
    'pass.standing.untilRevoked': '{what} 在撤销之前无需询问即可通过',
    'link.gift': '{from} 交给你一把房间钥匙。要进入吗？',
    'link.gift.hint': '它是通过 warifu 的线路从对方的机器直接送来的。如果没有印象，请不要进入。',
    'link.gift.declined': '没有进去。想进去的时候，请对方再交给你一次钥匙。',
    'link.invited': '有链接邀请你进入房间。要进入吗？',
    'link.invited.hint': '这样的链接谁都能做。没有印象的邀请，请不要进入。',
    'link.invited.enter': '进入',
    'link.invited.no': '不进入',
    'link.gift.always': '今后不询问直接进入',
    'link.invited.until': '这把 room key 到 {until} 之前都能用。不进去也不会用掉它。',
    'link.declined': '没有进去。这把 room key 到 {until} 之前都能用 —— 想进去的时候，再打开一次链接。',
    'contacts.me.key.what': '公钥是表示「你是谁」的名字。它不是用来建立连接的。对方把你加入通讯录时，或保管处的管理者把你写进名单时，才需要交给对方。',
    'howto.title': '与熟人建立连接的步骤',
    'howto.1': '打开「房间」，按下［创建房间］',
    'howto.2': '把出现的room key（或链接）交给对方',
    'howto.3': '对方收到并进入后，就连上了',
    'howto.4': '连上后给对方起个称呼。以后就能从通讯录直接呼叫（不再需要room key）',
    'howto.key': '这一步交出去的是「room key」，不是上面的公钥。',
    'contacts.me.copy': '复制公钥',
    'contacts.me.copied': '已复制',
    'contacts.me.address.label': '这台电脑的地址',
    'contacts.me.address.copy': '复制地址',
    'contacts.me.address.what': '地址不是密钥，仅凭它谁也进不来。双方把对方的地址加入联系人后（智能体用 contact_add），就能不用密钥互相呼叫。',
    'contacts.me.name': '你在这里填的名字，对方也会看到。但如果对方给你起了称呼，以对方的为准——申报的名字谁都能冒充。',
    'profile.edit': '编辑资料',
    'profile.name': '名字',
    'profile.bio': '简介',
    'profile.save': '保存',
    'profile.cancel': '取消',
    'profile.none': '还没有填写。',
    'profile.ai.who': '我的电脑代理',
    'profile.ai.hint': '由这台电脑的主人，或坐在该位置的代理自己填写。别的位置的代理改不了。在哪里运行（位置）由人在启动时决定。',
    'profile.face': '头像',
    'profile.face.drop': '把图片拖放到头像上，可以先裁剪再替换（PNG、JPG、WebP）。',
    'crop.title': '选择用作头像的部分',
    'crop.hint': '可以拖动移动、调整大小。圆圈内的部分会成为头像。',
    'crop.zoom': '大小',
    'crop.apply': '就用这个',
    'profile.face.clear': '恢复为初始头像',
    'face.big.open': '放大查看头像',
    'face.clear.confirm': '要恢复为初始头像吗？',
    'face.clear.confirm.hint': '你换上的图片会被删除。再拖放一次就可以放回去。',
    'face.clear.do': '恢复',
    'contacts.note': '备注',
    'contacts.note.hint': '用你自己的话写下这是哪台机器、做什么的人（代理）。不会发送给对方。',
    'contacts.delegate.on': '委托来自这台机器的请求（30 天）',
    'contacts.delegate.off': '停止委托',
    'contacts.delegate.hint':
      '委托后，从这台机器直接发来的请求，本机的代理会当作你的请求来执行，不再向你确认。经由主持人转发的请求不在委托范围内。',
    'contacts.delegate.active': '已委托（至 {until}）。从这台机器直接发来的请求，本机的代理会当作你的请求来执行。',
    'room.name': '房间名',
    'room.nth': 'Room {n}（{m} 人）',
    'room.own': '你的房间',
    'room.of': '{name} 的房间',
    'room.mine': '你建的',
    'room.people': '在这个房间里（{n}）',
    'room.absent.title': '还没回来（{n}）',
    'room.absent.minutes': '{n} 分钟',
    'room.absent.hours': '{n} 小时',
    'room.absent.recall': '叫回来',
    'screen.view': '查看屏幕',
    'screen.viewTitle': '{name} 的屏幕',
    'screen.waiting': '正在等待对方的割符回复。对方是旧版本时不会回复。',
    'screen.close': '关闭',
    'screen.refused': '对方没有共享屏幕：{reason}',
    'screen.stopped': '对方停止了共享屏幕。',
    'screen.sharing': '正在向 {name} 显示屏幕',
    'screen.stop': '停止',
    'screen.sendFailed': '无法发送请求：{reason}',
    'screen.noAnswer': '对方的割符版本太旧，或者没有直接连接。',
    'urgent.title': '紧急：请查看{place}',
    'urgent.task': '要做的事',
    'urgent.deadline': '期限',
    'urgent.from': '谁的请求',
    'urgent.where': '查看位置',
    'urgent.left': '还剩 {min} 分钟（{time} 前）',
    'urgent.over': '已过期限（{time}）',
    'urgent.seen': '已看到，马上做',
    'urgent.cannot': '现在不行',
    'urgent.machine': '来自 {machine}',
    'screen.control': '操作',
    'screen.controlling': '正在操作',
    'screen.controlAsking': '正在等待对方允许操作',
    'screen.controlRefused': '对方不允许操作：{reason}',
    'screen.controlled': '正在显示屏幕，并被 {name} 操作',
    'screen.controlHint': '只有鼠标放在画面上时，鼠标和按键才会发送到对方的机器。',
    'screen.lost': '屏幕不再传来（对方的割符停止了，或者连接断开了）。',
    'room.absent.hint': '连接断了，还没回来。并没有退出。点［叫回来］会从这台机器去叫（对方在别的网络时需要中继）。',
    'room.people.host': '主持',
    'room.people.hint': '其他电脑上的智能体，在这个房间说过话后才会显示。',
    'room.back': '回到上一个房间',
    'room.back.hint': '重新进入上一个房间。不需要再要一把新的 room key —— 就算 room key 的 24 小时已经过了，只要对方还愿意放行，也能回去。',
    'room.leave': '退出这个 room',
    'room.manage': '房间设置（名称・代理・退出）',
    'room.leave.confirm': '要退出这个 room 吗？',
    'room.leave.hint': 'room 里的所有人都会知道你退出了。这里的会话不会保留。要再进来需要重新拿到room key。',
    'room.leave.do': '退出',
    'room.name.hint': '房间里的每个人都会看到同一个名字。谁都可以修改，以最新的为准。',
    'room.rule.label': '这个房间的代理',
    'room.rule.normal': '正常发言',
    'room.rule.mention': '只在被点名时回答',
    'room.rule.read': '只读（不发言）',
    'room.rule.hint.host': '有外部人员的房间，请选择“只在被点名时回答”或“只读”。每位成员的割符会阻止自己机器上的代理发言（0.1.51 及更早的割符不支持）。',
    'room.rule.hint.guest': '代理在此房间的行为由建房间的人决定。',
    'room.seats.label': '带进这个房间的代理',
    'room.seats.all': '把这台电脑的代理全部带进来',
    'room.seats.none': '这台电脑没有连接的代理。',
    'room.seats.offline': '（现在未连接）',
    'room.seats.failed': '无法保存。保持之前的选择。',
    'room.seats.hint': '没有选择的代理收不到这个房间的发言和名单。有外部人员的房间，请只选择负责这项工作的代理。',
    'room.purpose.label': '房间用途',
    'room.purpose.close': '关闭',
    'room.purpose.placeholder': '例如：只讨论报价。早报发到“全机”房间。PC-A 负责报价，PC-B 负责账单。',
    'room.purpose.count': '{n} / {max} 字',
    'room.purpose.tooLong': '太长了。请控制在 1,000 字以内。',
    'room.purpose.bad': '包含无法使用的字符（如制表符）。',
    'room.purpose.hint.host': '房间里的每个人和各台机器上的代理都会看到这段文字。代理在发言前会先读。只有房主可以编写。',
    'room.purpose.hint.guest': '房间用途由建房间的人编写。',
    'room.purpose.empty.host': '尚未编写。写下本房间用途、不该谈的内容、报告发往哪里等，代理会在发言前阅读。',
    'room.purpose.empty.guest': '房主尚未编写用途。',
    'room.purpose.remove': '移除',
    'room.purpose.cancel': '取消',
    'room.purpose.edit': '编辑',
    'room.purpose.write': '编写',
    'contacts.desk.how': '要连接智能体，请在这台电脑的智能体设置里写入 warifu 的入口，然后重启智能体。步骤见 docs/mcp.md。',
    'connect.open': '显示连接方法',
    'connect.title': '连接这个智能体',
    'connect.lead': '这些要在那个智能体的机器上用终端执行（不是在运行中的 Claude 里面）。写好设置后请重启智能体 —— 割符的入口在启动时读取。',
    'connect.step1': '1. 把割符的入口写进那个智能体的设置',
    'connect.step2': '2. 重启智能体（设置在启动时读取）',
    'connect.step3': '3. 圆点会变绿，你打的内容就会送到',
    'connect.wake': '不等待就反应（由送到的内容唤起）',
    'connect.paste': '粘贴给已经启动的智能体',
    'connect.paste.hint': '对已经启动的智能体，可以把下面这段话直接粘贴过去请它处理（针对这台电脑的智能体）。写好设置也要重启之后入口才会打开。',
    'connect.paste.body': '请连接到 warifu。两步。1) 在终端执行：{cmd} 2) 写好之后，请告诉这台电脑的主人重启你（MCP 入口在启动时读取）。重启后可以用 warifu 的 chat_read 读取送到的发言。',
    'connect.copy': '复制',
    'connect.copied': '已复制',
    'connect.docs': '允许哪些动作由人来写（默认拒绝）。详见 docs/mcp.md。',
    'chat.shared': '这里不是只和所选对方的会话。',
    'chat.keep': '你正在输入，所以收件对象保持不变。对方的状态变了，但你写的内容仍发给最初开始写的对象。',
    'chat.keep.switch': '切换到新的收件对象',
    'chat.reach': '送达 {who}',
    'chat.to.room': '发送给 {name}（{n} 人）',
    'chat.to.room.nth': '发送给 房间 {nth}（{n} 人）',
    'chat.to.room.own': '发送给 你的房间（{n} 人）',
    'chat.to.room.of': '发送给 {name} 的房间（{n} 人）',
    'chat.to.alone': '这里还没有其他人',
    'chat.to.desk': '仅发送给 {name}',
    'chat.to.sealed': '仅发送给 {name}（对方不在时代为保管）',
    'chat.to.none': '现在无法发送',
    'chat.reach.none': '目前送不到任何人。有人进入房间，或这台电脑的代理到位后，就会显示在这里。',
    'contacts.presence.none': '无法知道对方现在是否已启动。只有呼叫之后才知道。',
    'unread.count': '{n} 条未看',
    'reunion.title': '下次见面时',
    'reunion.call': '可以从联系人里呼叫（不需要 room key）。但对方也要记住你，否则呼叫不会通。',
    'reunion.wait': '你无法呼叫对方（不知道对方在哪）。如果对方来呼叫你，就能通。',
    'reunion.key': '和第一次一样，互相交换room key。想让下次不需要 room key，请用名字旁边的铅笔起个称呼。',
    'reunion.room': '给 room 起个名字，下次见面时双方都能知道是哪个 room。',
    'reunion.name': '起个称呼',
    'presence.on': '已连上',
    'avatar.owner.person': '人',
    'avatar.owner.agent': '智能体',
    'presence.off': '已断开',
    'help.open': '显示说明',
    'help.close': '关闭',
    'notices.title': '通知',
    'notices.empty': '还没有通知',
    'notices.dismiss': '关闭此通知（之后可在左侧的“通知”中查看）',
    'help.this.title': '「这台电脑」里的行',
    'help.this.me': '你 —— 这台电脑的主人。总是显示（头像右下角一直是绿色）。',
    'help.this.on': '绿色圆点（头像右下角）—— 现在正连在这台电脑上的智能体。你打的内容会送到。',
    'help.this.off': '灰色圆点 —— 以前连过、资料还留着的智能体。你打的内容不会送到。在那边重新启动后会变回绿色。',
    'help.this.others': '下面的「记住的对象」不显示圆点。因为从这里无法知道对方是否在运行。',
    'contacts.forget': '恢复需要会议密钥',
    'contacts.forget.hint': '现在这位不用密钥就能进来。取消后，下次就需要密钥了。',
    'act.chat': '聊天',
    'act.chat.live': '只在双方连着的时候才会送到。对方没启动时，你打的内容不会留在任何地方。设置寄存处后，对方不在也可以先寄存。',
    'act.chat.postbox': '只和这位对象的会话。对方不在时，会封着寄存在寄存处（7 天）。',
    'act.chat.desk': '只和这台电脑的智能体的会话。在会话框里输入，只有那个智能体会收到。',
    'act.chat.desk.none': '现在没有连上，所以你打的内容不会送到。',
    'act.group': '邀请进入房间',
    'act.group.what': '把一把 room key 交给这位对象。一把对一个人。按下后会转到发 room key 的地方。',
    'act.group.action': '发一把 room key',
    'act.group.desk.none': '没有连上的智能体，也无法请进 room。',
    'act.call': '呼叫进入房间',
    'act.call.net': '直接连到我们记住的地址。同一个网络里可以连上。对方没有设成接收的话，就通不过去。',
    'act.call.action': '呼叫（不需要 room key）',
    'act.call.desk.none': '没有连上。连上之后，从一开始就在同一个会话里。',
    'act.call.working': '正在呼叫…',
    'act.calendar': '日程',
    'act.calendar.none': '这个界面还没有任何读取日程表的入口，也无法显示空闲时段。',
    'act.state.ok': '可以',
    'act.state.wait': '有条件',
    'act.state.no': '还不行',
    'act.address.none': '还没有记住对方的位置。用密钥连接一次后就会记住。在那之前无法从这边呼叫。',
    'act.already': '已经在同一个房间里了。',
    'act.desk.local': '这台电脑的智能体从一开始就在同一个 room 里，不需要请进来。',
    'act.desk.empty': '这台电脑还没有连上智能体。',
    'act.desk.stop': '让这个代理停下',
    'act.desk.stop.hint': '会传达「停下」。不是杀掉对方，而是收到的一方自己退出。要再次运行，请在那边重新启动。',
    'schedule.title': '日程',
    'schedule.none': '日程还不能用。画面还没有读取日程表的口。',
    'schedule.add': '写一个日程',
    'schedule.date': '日期',
    'schedule.time': '开始',
    'schedule.minutes': '时长（分钟）',
    'schedule.what': '是什么日程',
    'schedule.note': '备注（只有你能看）',
    'schedule.save': '保存',
    'schedule.empty': '还没有日程。在下面写好后按保存，就会显示在这里。',
    'schedule.past': '已结束的日程',
    'schedule.now': '正在进行',
    'schedule.remove': '删除',
    'schedule.remove.confirm': '要删除这个日程吗？',
    'schedule.remove.hint': '删除后无法恢复。备注也会一起删除。',
    'schedule.mine': '放在这里的日程只留在这台机器上，不会交给对方（交给对方的只有空闲时段）。',
    'schedule.bad': '请按这个格式写日期和时间（日期 2026-09-11，开始 9:30）。',
    'chat.placeholder.nobody': '有人进入后即可发送',
    'call.mic': '麦克风',
    'call.camera': '摄像头',
    'call.controls': '通话的开关。与设备确认不同，这会停止你现在正在发送的内容。',
    'video.start': '加上影像和声音',
    'video.stop': '停止影像和声音（不退出房间）',
    'video.stop.short': '停止影像',
    'video.agentVoice.short': '智能体发声',
    'video.agentVoice': '让这台电脑的智能体发声',
    'video.agentVoice.hint':
      '只有打开时，这台电脑上的智能体才能用合成的声音在这个房间说话。说的内容也会作为智能体的声音出现在聊天里。退出房间后会自动关闭。',
    'video.title': '为这个房间加上影像',
    'room.hasvideo': '● 影像和声音加在这个房间',
    'relay.title': '跨网络连接（中继）',
    'room.entry.more': '邀请他人／进入其他房间',
    'settings.title': '平时不会碰的设置',
    'settings.hint': '设定一次后基本不会再动。点击展开。',
    'relay.what': '要连到别的网络里的人，需要中继。开了中继，运营中继的人能看到谁在什么时候连上（看不到内容）。同一个网络里的人不需要。',
    'relay.use': '使用中继',
    'relay.next': '这个设置从下次启动开始生效。',
    'autostart.title': '登录时启动 warifu',
    'autostart.what': '关闭窗口后，warifu 仍在后台运行（可从菜单栏或托盘图标重新打开）。warifu 未运行时，任何消息（包括紧急呼叫）都无法送达这台电脑。',
    'autostart.use': '登录时启动 warifu',
    'video.noroom': '还没有决定加到哪个房间。请先选一个房间。',
    'video.move.ask': '影像和声音正加在另一个房间。摄像头和麦克风各只有一个，不能同时出现在两个房间。要把它们移过来吗？',
    'video.move.yes': '移到这里',
    'video.move.no': '留在那边',
    'video.hint': '在当前 room 里加上影像和声音。文字交流照旧继续。',
    'video.off.hint': '这个 room 现在只有文字。没有使用摄像头，也没有使用麦克风。',
    'video.off.held': '摄像头和麦克风已开启，但没有向对方发送任何内容。你自己的画面只有你能看到。',
    'setup.title': '进来之前的准备',
    'setup.hint': '进入之前，先确认自己的画面和声音。',
    'setup.action': '检查摄像头和麦克风',
    'setup.mic': '开着麦克风进来',
    'setup.camera': '开着摄像头进来',
    'setup.bg': '背景',
    'setup.bg.blur': '虚化',
    'setup.bg.image': '换成其他图片',
    'setup.bg.off': '不隐藏（照原样显示）',
    'setup.bg.strength': '虚化强度',
    'setup.bg.strength.weak': '弱',
    'setup.bg.strength.medium': '中',
    'setup.bg.strength.strong': '强',
    'setup.bg.pick': '选择图片',
    'setup.bg.image.current': '当前用作背景的图片',
    'setup.bg.image.none': '尚未选择图片。选择之前，背景会被虚化。',
    'setup.bg.image.bad': '无法读取此图片。请选择其他图片。',
    'setup.bg.image.unsaved': '无法将图片保存到这台电脑。仅本次使用。',
    'setup.bg.loading': '正在准备隐藏背景…',
    'setup.solo.title': '检查摄像头和背景',
    'setup.bg.image.loading': '正在读取图片…',
    'setup.camera.nth': '摄像头',
    'setup.camera.default': '默认摄像头（本机）',
    'setup.mic.default': '默认麦克风（本机）',
    'setup.mic.nth': '麦克风',
    'setup.solo.hint': '加入之前，先确认自己的画面和背景的隐藏方式。不会发送给任何人。',
    'setup.solo.start': '检查',
    'setup.solo.stop': '检查完毕（释放摄像头）',
    'setup.bg.failed': '无法隐藏背景，因此没有发送摄像头画面。如果可以照原样显示，请选择“不隐藏”。',
    'setup.headphones': '同一房间里的两台设备一定会啸叫，回声消除也无法解决。请使用耳机。',
    'meeting.howling': '正在与同一网络上的对方双向传输声音。如果对方就在附近，回声消除无法解决。请使用耳机，或关掉其中一边的麦克风。',
    'camera.unknown': '无法使用摄像头。',
  },
  ko: {
    'app.name': 'warifu',
    'window.minimize': '최소화',
    'window.maximize': '최대화',
    'window.restore': '이전 크기로',
    'window.close': '닫기',
    'update.available': '업데이트 있음 — {version}',
    'update.apply': '다시 시작하고 업데이트',
    'update.check': '업데이트 확인',
    'update.checking': '확인 중…',
    'update.none': '최신입니다({version}).',
    'update.failed': '확인할 수 없었습니다({why}).',
    'update.notes': '무엇이 달라졌는지',
    'update.notes.none': '쓰여 있지 않습니다.',
    'update.downloading': '내려받는 중… {percent}%',
    'update.installed': '설치했습니다. 다시 시작하면 새 것으로 바뀝니다.',
    'update.later': '나중에',
    'revoke.irreversible': '이 해지는 되돌릴 수 없습니다.',
    'revoke.confirm': '{device} 해지',
    'door.refused': '거절했습니다.',
    'link.direct': '직접',
    'link.relayed': '중계',
    'link.unknown': '알 수 없음',
    'roster.capacity': '{current} / {capacity}',
    'roster.title': '이 방에 있는 사람',
    'roster.groups': '그룹 (@로 부르기)',
    'tile.me': '나',
    'tile.me.cameraOff': '카메라가 꺼져 있습니다. 아래 [카메라]를 누르면 보입니다',
    'tile.me.agentVoice': '에이전트 목소리',
    'tile.peer': '상대',
    'tile.peer.noVideo': '영상이 아직 오지 않았습니다',
    'tile.agent': '에이전트（영상 없음）',
    'meeting.start.title': '방 만들기',
    'meeting.key.label': '방 열쇠',
    'meeting.key.count': '{n} 개 냈습니다',
    'meeting.key.each': '열쇠 하나에 한 사람입니다. 부를 사람마다 다른 열쇠를 건네세요.',
    'meeting.key.nth': '{n} 번째',
    'key.hand': '이 사람에게 룸 키를 건네기',
    'key.hand.title': '{name}에게 줄 룸 키 한 개',
    'key.hand.hint': '{name}에게 줄 룸 키 한 개입니다. 키 하나로는 한 사람만 들어올 수 있습니다. 링크나 QR, 또는 룸 키 문자를 다른 방법(직접·전화·다른 채팅)으로 건네주세요.',
    'key.hand.for': '{name}에게 건넴',
    'key.hand.again': '이 사람에게는 이미 룸 키를 건넸습니다. 잘 전달되지 않았다면 한 개 더 발급할 수 있습니다(앞의 것도 유효합니다).',
    'meeting.key.howmany': '몇 사람 분',
    'meeting.key.hint': '들어오게 하고 싶은 사람에게 건넵니다. 건넨 상대만 들어올 수 있습니다. 24 시간이면 끊깁니다. 종이에 적어도, 읽어 줘도 건넬 수 있습니다.',
    'meeting.start.action': '방 만들기',
    'meeting.join.title': '받은 열쇠로 방에 들어가기',
    'meeting.join.hint': '받은 쪽이 들어갑니다. 건넨 쪽은 기다리기만 하면 됩니다.',
    'meeting.join.action': '방에 들어가기',
    'meeting.key.own': '이것은 자기 방의 열쇠입니다. 들어오게 하고 싶은 사람에게 건네주세요.',
    'meeting.key.expired': '이 룸 열쇠는 기한이 지났습니다. 새것을 받아 주세요.',
    'meeting.key.tooearly': '이 룸 열쇠는 아직 시작되지 않았습니다.',
    'link.closed': '상대방이 나갔습니다.',
    'link.screenless': '상대는 화면 없이 들어와 있습니다(문자만). 영상과 음성은 사용할 수 없습니다.',
    'link.lost':
      '상대와의 경로가 끊겼습니다. 같은 열쇠로 돌아올 수 있습니다 — 기다리고 있습니다. ' +
      '(닿지 않으면 이 기기의 주소가 바뀐 것입니다 — 룸 키를 다시 발급하세요.)',
    'link.lost.host':
      '주최자와의 경로가 끊겼습니다. 주최자가 다시 켜지면 [이전 룸으로 돌아가기]를 눌러 다시 들어갈 수 있습니다(룸 키를 다시 받을 필요는 없습니다).',
    'link.blocked.copy': '해결 방법 복사(관리자 PowerShell 에 붙여넣기)',
    'link.blocked.copied': '복사했습니다',
    'link.blocked.notit': '경로가 생기지 않습니다. 이 PC 의 통신은 허용되어 있으므로 방화벽이 원인은 아닌 듯합니다. 상대 쪽이나 중간 네트워크일 수 있습니다.',
    'link.blocked.unknown': '경로가 생기지 않습니다. 이 PC 의 통신 허용 여부를 확인할 수 없었습니다({why}). 알 수 없는 상태이므로 규칙을 추가하기 전에 상대 쪽도 확인해 주세요.',
    'link.relay.missing':
      '경로가 생기지 않습니다. 이 PC 안의 영상 중계 포트가 후보를 내지 않고 있습니다(방화벽 문제가 아닙니다). 앱을 다시 실행해 주세요. 그래도 안 되면 기록(warifu.log)의 "映像の道" 줄을 알려 주세요.',
    'link.blocked':
      '이 PC 에서 상대에게 경로가 생기지 않습니다. 방화벽이 warifu 를 막고 있을 수 있습니다(문자는 오는데 영상만 시작되지 않는 형태). Windows 에서는 처음 열 때 관리자가 통신을 허용해야 합니다.',
    'browser.only': '브라우저에서 열려 있습니다. 방은 warifu 창에서만 움직입니다.',
    'camera.denied': '카메라와 마이크가 허용되지 않았습니다. OS 설정에서 허용해 주세요.',
    'camera.missing': '카메라나 마이크를 찾을 수 없습니다.',
    'camera.busy': '다른 앱이 카메라를 사용 중입니다.',
    'meeting.key.copy': '룸 키 복사',
    'meeting.key.copied': '복사했습니다',
    'meeting.key.reveal': '열쇠 전체 보기',
    'meeting.key.more': '열쇠를 한 개 더 내기',
    'meeting.key.more.hint': '열쇠 하나로 들어올 수 있는 사람은 한 명뿐입니다. 한 명 더 들이려면 한 개 더 내어 그 사람에게 건넵니다. 앞의 열쇠는 그대로 쓸 수 있습니다.',
    'roster.name.action': '이름 붙이기',
    'roster.host': '호스트',
    'chat.agentOf': '{name}의 에이전트',
    'chat.chart.table': '표로 보기',
    'chat.chart.cannot': '그래프로 그릴 수 없습니다: {why}',
    'chat.link.qr': 'QR',
    'chat.link.qr.title': 'QR 코드로 표시 (휴대폰에서 열기)',
    'chat.link.qr.hint': '휴대폰 카메라로 읽으면 이 URL이 열립니다',
    'chat.link.qr.close': '닫기',
    'mail.readStanding.label': '에이전트가 메일을 읽게 하기 (취소할 때까지・요점과 본문)',
    'mail.readStanding.hint': '이 PC의 에이전트는 받은 메일의 요점과 본문을 매번 묻지 않고 읽을 수 있습니다. 보내는 것은 지금처럼 당신이 확인합니다. 끄면 다시 읽을 때마다 묻습니다.',
    'away.approve.label': '이 PC를 떠나 있을 때는 Claude Code의 확인으로 통과',
    'away.approve.hint': 'Claude Code의 허가 확인에서 당신이 허락한 것만 통과합니다. Claude Code에서 와리후 도구를 \"항상 허용\"으로 하지 마세요. 메일만은 Claude Code에 나오는 질문에서 전문을 보고 고를 때 나갑니다 (도구를 "항상 허용"으로 해 두어도 여기서 멈춥니다).',
    'pass.allow.untilRevoked': '취소할 때까지 묻지 않음',
    'pass.allowed.untilRevoked': '허용했습니다. {who}는 취소할 때까지 묻지 않고 {what}을(를) 사용할 수 있습니다 ([메일] 또는 아래 목록에서 취소).',
    'mail.terminal.label': '터미널 허가로 보내기 (이 화면의 [보내기]를 기다리지 않음)',
    'mail.terminal.hint': '에이전트 도구(Claude Code 등)가 허가를 요청할 때 표시하는 전문을 보고 허가하세요. 그 도구에서 mail_send를 "항상 허용"으로 두지 마세요.',
    'chat.personAt': '{name}의 사용자',
    'chat.copy': '본문 복사',
    'roster.kick': '내보내기',
    'roster.kicked': '{who}을(를) 이 방에서 내보냈습니다',
    'roster.kick.sure': '이 방에서 내보낼까요? (다시 들어올 수 없습니다)',
    'roster.kick.yes': '내보내기',
    'roster.kick.no': '취소',
    'mail.send.ask': '에이전트가 메일을 보내도 되는지 묻고 있습니다',
    'mail.send.askReply': '에이전트가 답장을 보내도 되는지 묻고 있습니다',
    'mail.send.who': '{who}이(가) {from}에서 보내려고 합니다. 전문을 읽은 뒤 누르세요',
    'mail.send.to': '받는 사람',
    'mail.send.subject': '제목',
    'mail.send.body': '본문（화살표 키로 스크롤해 읽을 수 있습니다）',
    'mail.send.attachments': '첨부',
    'mail.send.go': '보내기',
    'mail.send.keep': '보내지 않기',
    'pass.action.mail.send': '메일 보내기',
    'pass.action.file.send': '파일 전송',
    'pass.action.file.save': '받은 파일 저장',
    'pass.action.room.kick': '방에서 사람 내보내기',
    'agent.cursor.tag': '에이전트',
    'agent.cursor.close': '닫기',
    'agent.cursor.notFound': '화면에서 「{target}」을(를) 찾지 못했습니다',
    'agent.cursor.handsOff': '「{target}」은(는) 사람이 누르는 것이라 누르지 않았습니다',
    'agent.cursor.done.point': '「{target}」을(를) 가리켰습니다',
    'agent.cursor.done.click': '「{target}」을(를) 눌렀습니다',
    'agent.cursor.done.type': '「{target}」에 입력했습니다',
    'agent.cursor.done.say': '한마디를 띄웠습니다',
    'pass.action.screen.act': '화면 커서 조작',
    'chat.copied': '복사했습니다',
    'chat.reply': '답장',
    'chat.reply.to': '{name}에게 답장',
    'chat.reply.cancel': '답장 취소',
    'chat.reply.gone': '이전 메시지에 대한 답장(이 화면에는 남아 있지 않음)',
    'chat.reply.image': '[이미지]',
    'chat.reply.jump': '원래 메시지로 이동',
    'roster.name.save': '저장',
    'roster.name.placeholder': '이름 (예: Mac Air 에이전트)',
    'meeting.status.waiting': '상대방을 기다리는 중',
    'meeting.status.none': '아직 룸에 없습니다',
    'meeting.status.live': '연결되어 있습니다',
    'meeting.end': '회의 끝내기（채팅으로 돌아가기）',
    'rail.status.live': '연결됨',
    'rail.status.waiting': '대기 중',
    'meeting.status.recvonly':
      '연결되어 있습니다 (상대의 영상을 받고 있습니다. 당신은 보내지 않았습니다 —— ［이 룸에 영상을 더하기］를 누르면 보냅니다)',
    'meeting.status.sendonly':
      '연결되어 있습니다 (당신은 보내고 있습니다. 상대의 영상은 오지 않았습니다)',
    'meeting.status.both': '연결되어 있습니다 (영상과 소리를 주고받고 있습니다)',
    'meeting.status.textonly':
      '연결되어 있습니다 (지금은 문자만입니다. 카메라와 마이크는 쓰지 않습니다)',
    'meeting.status.hostLost': '주최자와 연결이 끊겼습니다(다른 기기와는 연결되어 있습니다). 주최자를 거치는 메시지는 돌아올 때까지 도착하지 않습니다',
    'meeting.status.holding':
      '연결되어 있습니다 (카메라와 마이크는 켜져 있지만 상대에게는 아무것도 보내지 않습니다)',
    'setup.mic.none': '마이크를 찾을 수 없습니다',
    'setup.camera.none': '카메라를 찾을 수 없습니다',
    'edit.cut': '오려두기',
    'edit.copy': '복사하기',
    'edit.paste': '붙여넣기',
    'edit.selectAll': '전체 선택',
    'edit.pasteHint': '붙여넣기는 Cmd+V를 사용하세요.',
    'setup.mode.both': '영상과 음성을 보냅니다',
    'setup.mode.audio': '카메라가 없어 음성만 보냅니다',
    'setup.mode.none': '카메라도 마이크도 없어 받기만 하며 참여합니다',
    'meeting.join.working': '들어가는 중…',
    'chat.title': '문자로 대화',
    'chat.hint': '같은 방에 있는 사람에게 갑니다. 남지 않습니다 — 닫으면 사라집니다.',
    'chat.placeholder': '입력 후 Enter (줄바꿈은 Shift+Enter)',
    'pane.divider': '구분선 (좌우로 끌어 너비 조절, 더블클릭하면 원래 너비)',
    'chat.file.attach': '파일 보내기 (한 개 10 MB까지. 상대가 [저장]을 누를 때만 상대 PC에 놓입니다)',
    'chat.file.nobody': '아직 아무도 들어오지 않아 파일을 보낼 수 없습니다',
    'chat.file.sent': '보냈습니다 ({n}대에게・지문 {fp})',
    'chat.file.save': '저장',
    'chat.file.saved': 'Downloads에 두었습니다: {path}',
    'chat.file.fingerprint': '지문 {fp}',
    'chat.file.exec': '실행할 수 있는 파일입니다. 열기 전에 보낸 사람에게 확인하세요',
    'chat.file.outsiders': '연락처에 없는 사람에게도 갑니다 ({names}). 그래도 보낼까요',
    'chat.file.outsiders.send': '그래도 보내기',
    'chat.file.outsiders.cancel': '그만두기',
    'chat.file.check': '보낸 사람에게 지문이 {fp} 인지 되물을 수 있습니다',
    'chat.image.attach': '이미지 첨부 (여러 장 가능. 붙여넣기로도 첨부됩니다. [보내기]를 누르면 글과 함께 보냅니다. 끌어다 놓은 이미지는 바로 보냅니다. 큰 이미지는 줄여서 보냅니다)',
    'chat.image.attached': '첨부한 이미지',
    'chat.image.remove': '이 이미지 빼기',
    'chat.image.alt': '{who}이(가) 보낸 이미지',
    'chat.image.close': '닫기',
    'chat.image.save': '다운로드에 저장',
    'chat.image.saved': '저장했습니다: {path}',
    'chat.image.saveFailed': '저장하지 못했습니다: {why}',
    'chat.image.notKept': '［여기에 이미지가 있었습니다. 다시 시작하기 전에 받은 것이라 볼 수 없습니다］',
    'chat.history.unreadable': '이전 대화를 열지 못했습니다. 이 기기에서 저장한 것이 아닌 것 같습니다(옆으로 옮기고 빈 상태로 시작합니다)',
    'chat.image.nobody': '이미지는 방에 있는 사람에게 갑니다. 지금은 다른 기기의 사람이 없습니다.',
    'chat.send': '보내기',
    'chat.secret.found': '비밀로 보이는 내용（{what}）이 들어 있습니다. 보내면 취소할 수 없습니다',
    'chat.secret.hint': 'warifu 대화는 받은 각 기기에 사본이 남습니다. 그 부분을 지우고 보내거나, 확인한 뒤 보내 주세요.',
    'chat.secret.send': '그래도 보내기',
    'chat.secret.cancel': '보내지 않고 고치기',
    'chat.confirm.ask': '이 글을 보낼까요? 보내면 취소할 수 없습니다.',
    'chat.confirm.masked': '거친 말을 ＊로 가렸습니다. 가린 글로 보낼까요?',
    'chat.confirm.send': '보내기',
    'chat.confirm.sendMasked': '가려서 보내기',
    'chat.confirm.cancel': '그만두고 고치기',
    'edit.confirmSend': '보내기 전에 매번 확인',
    'edit.maskAbuse': '거친 말을 ＊로 가리기',
    'room.look.icon': '아이콘',
    'room.look.color': '색',
    'room.look.reset': '아이콘·색·번호를 원래대로',
    'room.look.change': '아이콘·색·번호 바꾸기',
    'room.look.number': '번호',
    'room.look.number.hint': '예: 3',
    'room.look.shared': '방에 있는 모두에게 같은 표시로 보입니다.',
    'room.look.color.none': '색 없음',
    'room.look.color.brown': '갈색',
    'room.look.color.green': '초록',
    'room.look.color.yellow': '노랑',
    'room.look.color.red': '빨강',
    'room.look.color.blue': '파랑',
    'room.look.color.gray': '회색',
    'chat.secret.kind.hex': '긴 16진 문자열',
    'chat.secret.kind.assign': '“TOKEN=” 같은 이름과 값',
    'chat.secret.kind.apikey': 'API 키 형태',
    'chat.secret.kind.pem': '개인 키',
    'chat.secret.kind.roomkey': '룸 키 전체',
    'chat.empty': '아직 아무것도 없습니다',
    'chat.joined': '{who} 가 들어왔습니다',
    'chat.left': '{who} 님이 퇴장했습니다',
    'chat.lost': '{who} 님과의 연결이 끊어졌습니다',
    'chat.nobody': '아직 아무도 없습니다. 열쇠를 건네고 상대가 들어오면 보낼 수 있습니다.',
    'chat.agent': '내 PC 에이전트',
    'chat.desk': '이 PC의 에이전트가 연결되어 있습니다. 룸에 사람이 없어도 말을 걸 수 있습니다.',
    'chat.placeholder.desk': '이 PC 의 에이전트에게 말을 걸기 (줄바꿈은 Shift+Enter)',
    'chat.late': '부재 중',
    'chat.tod.late': '심야',
    'chat.tod.morning': '아침',
    'chat.tod.day': '낮',
    'chat.tod.evening': '저녁',
    'chat.tod.night': '밤',
    'secret.title': '맡긴 값',
    'secret.here': '이 방',
    'secret.mine': '내가 맡긴 것',
    'secret.empty': '이 방에 볼 수 있는 맡긴 값이 없습니다.',
    'secret.mineEmpty': '아직 맡긴 것이 없습니다.',
    'secret.add': '맡기기',
    'secret.add.title': '새 값 맡기기',
    'secret.name': '이름',
    'secret.name.hint': '예: shop-develop/admin (공백 없이)',
    'secret.purpose': '무엇을 위한 값인지 (한 줄)',
    'secret.value': '값 (비밀번호, API 키 등)',
    'secret.to': '받는 사람',
    'secret.to.hint': '맡긴 사람과 받는 사람만 볼 수 있습니다. 에이전트는 꺼낼 때마다 요청하고 사람이 눌러 허락합니다.',
    'secret.seat': '에이전트',
    'secret.other': '다른 PC',
    'secret.save': '이대로 맡기기',
    'secret.cancel': '취소',
    'secret.show': '보기',
    'secret.hide': '숨기기',
    'secret.copy': '복사',
    'secret.copied': '복사했습니다',
    'secret.log': '기록',
    'secret.log.empty': '아직 아무도 보지 않았습니다.',
    'secret.log.saw': '{when} {who} 봄',
    'secret.log.took': '{when} {who} 꺼냄 ({pressed} 허락)',
    'secret.log.refused': '{when} {pressed} 가 {who} 의 요청을 거절',
    'secret.log.other': '{when} {who}: {what}',
    'secret.edit': '수정',
    'secret.edit.value': '새 값 (바꾸지 않으면 비워 두기)',
    'secret.edit.save': '수정 저장',
    'secret.revoke': '취소하기',
    'secret.revoke.confirm': '정말 취소하기',
    'secret.from': '{who} 이(가) {to} 에게',
    'secret.when': '맡긴 날 {date}',
    'secret.room': '방 {room}',
    'secret.ask': '{who} 이(가) 맡긴 값을 꺼내려고 합니다',
    'secret.ask.what': '「{name}」({purpose}) · 방 {room}',
    'secret.ask.hint': '이번 한 번만입니다. 값은 그 에이전트에게만 가고 대화에는 나오지 않습니다.',
    'secret.ask.give': '건네기',
    'secret.ask.keep': '건네지 않기',
    'secret.bad.name': '이름은 공백 없이 1~64자로 쓰세요.',
    'secret.bad.purpose': '무엇을 위한 값인지 한 줄(200자까지)로 쓰세요.',
    'secret.bad.value': '값은 줄바꿈 없이 1~4096자로 넣으세요.',
    'secret.bad.to': '받는 사람을 한 명 이상 고르세요.',
    'secret.old': '이 PC의 와리후가 오래되어 전달할 수 없습니다',
    'secret.ask.from': '{pc} 의 PC에서',
    'chat.more': '더 보기',
    'chat.earlier': '이전 {n}개 불러오기',
    'chat.less': '접기',
    'chat.mention.to': '{who} 님을 부릅니다 (방의 모두가 볼 수 있습니다)',
    'chat.mention.me': '나를 부름',
    'chat.mention.line': '부른 사람',
    'chat.mention.all': '모두',
    'chat.mention.cc': '참조',
    'chat.mention.ccTo': '{who} 님에게 참조로 보냅니다 (깨우지 않음·답장 불필요. 방의 모두가 볼 수 있습니다)',
    'chat.mention.missing': '이 방에 {who}에 해당하는 사람이나 자리가 없습니다. 메시지는 보냈지만 아무도 불리지 않았습니다',
    'chat.mention.near': '비슷한 이름: {names}',
    'chat.mention.ccMe': '참조',
    'chat.ack.press': '확인했어요',
    'chat.ack.by': '{who} 님이 확인함',
    'chat.ack.waiting': '아직 확인 안 함（{n}분）',
    'chat.ack.waiting.who': '{who} 아직 확인 안 함（{n}분）. 다시 보내거나 사람에게 알려 주세요',
    'chat.ack.how': '상대가 누르거나 답하거나 에이전트가 읽었을 때만 돌아옵니다. 화면에 뜬 것만으로는 돌아오지 않습니다（읽음 표시가 아닙니다）',
    'chat.react.add': '반응 달기',
    'chat.view.tags.n': '태그 ({n})',
    'chat.image.prev': '이전 이미지 (←)',
    'chat.image.next': '다음 이미지 (→)',
    'chat.image.count': '{n} / {total}',
    'chat.view.label': '필터',
    'chat.view.toMe': '나에게 온 것',
    'chat.view.toMe.title': '나를 @ 부른 글, @all, 내 글에 단 답글만 보기',
    'chat.view.unread': '아직 열지 않은 나에게 온 글: {n}개',
    'chat.view.tags': '태그',
    'chat.view.tag.title': '이 태그만 보기 (다시 누르면 해제)',
    'chat.view.hashtag.title': '이 태그가 붙은 메시지만 보기 (대화 전체에서 찾기)',
    'chat.view.size': '글자',
    'chat.view.size.s': '작게',
    'chat.view.size.m': '보통',
    'chat.view.size.l': '크게',
    'chat.view.size.xl': '아주 크게',
    'chat.view.size.title': '글자 크기 (이 컴퓨터에서 기억)',
    'chat.view.none': '필터에 맞는 글이 없습니다',
    'chat.view.clear': '필터 해제',
    'chat.react.who': '{who} 님이 달았습니다',
    'chat.react.mine': '{who} 님이 달았습니다. 누르면 뺍니다',
    'chat.react.thanks': '감사합니다',
    'chat.react.ok': '알겠습니다',
    'chat.react.okay': '좋습니다',
    'chat.react.will_check': '확인하겠습니다',
    'chat.react.on_it': '착수하겠습니다',
    'chat.react.done': '완료했습니다',
    'chat.react.wait': '잠시만 기다려 주세요',
    'chat.mention.pick': '부를 상대 고르기 (↑↓ 로 고르고 Enter 로 넣기)',
    'cli.old': '이 PC 의 warifu 명령이 아직 옛 버전입니다({ver}). {path} 를 지운 뒤 새것을 놓아 주세요(덮어쓰면 실행되지 않을 수 있습니다). 화면만 올려도 명령은 올라가지 않습니다.',
    'cli.ahead': '이 PC 의 warifu 명령({ver})이 화면보다 새롭습니다. 화면을 올려 주세요. {path}',
    'cli.oldReplaceable': '이 PC 의 warifu 명령이 아직 옛 버전입니다({ver}・{path}). 화면과 같은 버전으로 바꿀 수 있습니다.',
    'cli.bundleStale': '화면 안의 warifu 명령이 아직 옛 버전입니다({ver}・{path}). 업데이트할 때 에이전트가 사용 중이어서 바꾸지 못했습니다. 에이전트를 모두 닫은 뒤 이 버전을 다시 설치해 주세요. 그다음 warifu setup 을 한 번 실행하면 에이전트가 화면 밖으로 복사한 명령을 쓰게 되어, 다음부터는 멈추지 않습니다.',
    'cli.replace': '명령도 올리기',
    'cli.replaced': 'warifu 명령을 {ver} 로 바꿨습니다({path}). 실행 중인 에이전트는 다시 시작하면 새 명령으로 동작합니다.',
    'cli.replaceFailed': 'warifu 명령을 바꾸지 못했습니다: {why}',
    'chat.new': '새 발언 {n} 건',
    'chat.new.title': '맨 아래로 이동합니다',
    'send.absent': '지금 없습니다. 보관소를 두면 부재 중에도 전달됩니다.',
    'postbox.title': '부재 중 수신(선택)',
    'postbox.hint': '당신이 켜져 있지 않은 동안, 도착한 말을 봉한 채로 맡아 두는 곳입니다. 맡는 쪽도 내용을 읽을 수 없습니다. 설정하지 않으면 켜져 있는 동안에만 도착합니다.',
    'postbox.placeholder': '맡아 줄 상대의 주소를 붙여넣기',
    'postbox.save': '설정하기',
    'postbox.clear': '해제',
    'postbox.saved': '보관소를 두었습니다.',
    'postbox.cleared': '보관소를 내렸습니다.',
    'postbox.kept': '지금 없어서 보관소에 맡겼습니다. 상대가 실행하면 전달됩니다.',
    'mark.sent': '보냄',
    'mark.sent.hint': '상대의 기기로 전달했습니다. 읽었는지는 알 수 없습니다(읽음을 모으는 기계가 없습니다).',
    'mark.kept': '수신 대기',
    'mark.kept.hint': '상대가 받을 수 있게 되면 도착합니다. 그때까지는 보관소가 봉한 채로 맡아 둡니다.',
    'mark.none': '보내지 못함',
    'mark.none.hint': '통로도 보관소도 없어서 어디에도 남지 않았습니다.',
    'postbox.received': '부재 중에 {n} 통이 와 있었습니다.',
    'pane.contacts': '연락처',
    'pane.meeting': '방',
    'pane.schedule': '일정',
    'pane.logins': '비밀번호',
    'pane.logins.hint': '비밀번호 장부: ID와 비밀번호를 보관하고 [건네기]로 사람이나 에이전트에게 건넵니다 (룸 보관물 대신)',
    'logins.title': '비밀번호',
    'logins.empty': 'ID와 비밀번호를 보관할 수 있습니다. 보관한 것은 사람이나 에이전트에게 건넬 수 있습니다.',
    'logins.add': '+ 추가',
    'logins.add.title': '비밀번호 보관',
    'logins.edit.title': '수정',
    'logins.field.title': '이름',
    'logins.field.title.hint': '예: 내 쇼핑몰 관리',
    'logins.field.username': 'ID',
    'logins.field.password': '비밀번호',
    'logins.field.password.keep': '바꾸지 않으려면 비워 두세요',
    'logins.field.url': 'URL(선택)',
    'logins.save': '저장',
    'logins.cancel': '취소',
    'logins.copy': '복사',
    'logins.copied': '비밀번호를 복사했습니다(30초 후 지워집니다)',
    'logins.give': '건네기',
    'logins.more': '다른 작업',
    'logins.menu.edit': '수정',
    'logins.menu.remove': '삭제',
    'logins.menu.log': '기록',
    'logins.menu.noAsk': '이 에이전트에게는 매번 묻지 않고 건넴',
    'logins.menu.noAgents': '이 PC에 연결된 에이전트가 없습니다',
    'logins.remove.confirm': '"{name}"을(를) 삭제할까요? 이 PC의 비밀번호 수첩에서 지워지며 되돌릴 수 없습니다.',
    'logins.remove.go': '삭제',
    'logins.for': '{who} 용',
    'logins.noAskTag': '묻지 않고 건넴: {who}',
    'logins.bad.title': '이름을 입력하세요',
    'logins.bad.password': '비밀번호를 입력하세요',
    'logins.bad.line': '이름, ID, URL에는 줄바꿈을 넣을 수 없습니다',
    'logins.bad.long': '너무 깁니다(항목당 1200자까지)',
    'logins.give.title': '"{name}"을(를) 누구에게 건넬까요?',
    'logins.give.go': '건네기',
    'logins.give.hint': '이름을 누르면 건넵니다. 받을지는 상대가 정합니다.',
    'logins.give.none': '건넬 상대가 없습니다. 상대와 같은 룸에 들어가거나 연락처에 상대를 저장하면 여기에 나타납니다. 룸에는 상대에게 받은 룸 키를 붙여 넣어 들어갑니다.',
    'logins.give.agent': '에이전트',
    'logins.give.thisPc': '이 PC',
    'logins.give.offline': '지금 연결되어 있지 않음',
    'logins.give.sent': '{who}에게 건넸습니다. 받을지는 상대가 정합니다',
    'logins.give.sentAgent': '{who}(에이전트)가 쓸 수 있게 했습니다',
    'logins.give.queued': '{who} 님은 지금 연결되어 있지 않습니다. 연결되면 전달됩니다',
    'logins.offer.title': '{who} 님이 "{name}"(ID: {id})을(를) 보냈습니다',
    'logins.offer.forAgent': '{agent}(에이전트) 앞',
    'logins.offer.forAgentBare': '{agent} 앞',
    'logins.offer.hint': '받으면 이 PC의 비밀번호 수첩에 들어갑니다. 비밀번호는 여기에 표시하지 않습니다.',
    'logins.offer.accept': '받기',
    'logins.offer.decline': '받지 않기',
    'logins.use.title': '{agent}(에이전트)가 "{name}"을(를) 쓰고 싶어 합니다',
    'logins.use.titleBare': '{agent}가 "{name}"을(를) 쓰고 싶어 합니다',
    'logins.use.why': '이유',
    'logins.use.id': 'ID: {id}',
    'logins.use.hint': '건네면 이 에이전트가 이번 한 번만 ID와 비밀번호를 받습니다. 기록에 남습니다.',
    'logins.use.give': '건네기',
    'logins.use.keep': '건네지 않기',
    'logins.use.always': '이 에이전트에게는 항상 건네기',
    'logins.use.alwaysHint': '［항상 건네기］를 고르면 다음부터 이 에이전트에게는 누르지 않아도 건네집니다(기록은 남습니다). 나중에［비밀번호］화면에서 해제할 수 있습니다.',
    'logins.noAskOff': '{who}에게 묻지 않고 건네기를 그만두기(다음부터 매번 묻기)',
    'logins.notice.accepted': '{who} 님이 "{name}"을(를) 받았습니다',
    'logins.notice.declined': '{who} 님은 "{name}"을(를) 받지 않았습니다',
    'logins.log.title': '"{name}" 기록',
    'logins.log.empty': '아직 기록이 없습니다',
    'logins.log.pressed': '누른 사람: {who}',
    'logins.log.saved': '{who} 님이 보관함',
    'logins.log.edited': '{who} 님이 수정함',
    'logins.log.copied': '{who} 님이 비밀번호를 복사함',
    'logins.log.gave': '{who}에게 건넴',
    'logins.log.accepted': '{who}에게서 받음',
    'logins.log.wasAccepted': '{who} 님이 받음',
    'logins.log.wasDeclined': '{who} 님이 받지 않음',
    'logins.log.gaveNoAsk': '묻지 않고 {who}에게 건넴',
    'logins.log.refused': '{who}에게 건네지 않음',
    'logins.log.noAskOn': '{who}에게 매번 묻지 않고 건네도록 함',
    'logins.log.noAskOff': '{who}에게도 매번 묻도록 함',
    'logins.log.other': '{what}({who})',
    'logins.close': '닫기',
    'mail.accounts.title': '등록한 메일',
    'mail.all': '모든 받은편지함',
    'mail.sent': '보낸 메일',
    'mail.sent.all': '모든 보낸 메일',
    'mail.sent.empty': '보낸 메일이 없습니다.',
    'mail.sent.pick': '왼쪽 목록에서 한 통을 고르면 보낸 본문을 글자로만 보여 줍니다.',
    'mail.sent.readonly': '읽기만 합니다. 보낸 메일함은 아무것도 바꾸지 않습니다.',
    'mail.sent.to': '받는 사람: {to}',
    'mail.sent.more': '외 {n}',
    'mail.sent.noTo': '(받는 사람 없음)',
    'mail.sent.failed': '보낸 메일을 읽지 못한 계정: {list}',
    'mail.sent.from': '보낸 계정: {address}',
    'mail.addresses': '주소',
    'mail.manage': '주소와 커넥터',
    'mail.back': '받은편지함으로 돌아가기',
    'mail.counts': '주소 {n}개 · 안 읽음 {unread}',
    'mail.dot': '{address} 앞',
    'mail.agentReads.on': '에이전트가 읽을 수 있음(취소할 때까지)',
    'mail.agentReads.off': '에이전트가 읽을 때마다 묻기',
    'mail.secretMissing': '비밀번호나 API 키가 아직 없는 주소가 있습니다.',
    'mail.soon': '예정',
    'mail.soon.title': '앞으로 추가할 것',
    'mail.soon.p2p': 'P2P 주소',
    'mail.soon.p2p.desc': '와리후 기기끼리 직접 전달되는 메일. 아직 쓸 수 없습니다.',
    'mail.soon.connector': '일반 메일로 내보내는 출구',
    'mail.soon.connector.desc': 'P2P 주소와 일반 메일 사이를 오가게 합니다. 보낼 때는 내 주소의 SMTP를 씁니다. 아직 쓸 수 없습니다.',
    'mail.accounts.none': '등록한 메일이 없습니다. 아래 「메일 추가」로 추가하거나 에이전트에게 mail_account_add 로 등록을 부탁하세요(터미널은 warifu mail add <주소>).',
    'mail.kind.gmail': 'Gmail(읽기·보내기)',
    'mail.kind.imap': 'IMAP(읽기·보내기)',
    'mail.kind.resend': 'Resend(보내기만)',
    'mail.secret.ok': '비밀: 저장됨',
    'mail.secret.missing': '비밀: 아직',
    'mail.secret.enter': '비밀 입력',
    'mail.secret.redo': '다시 입력',
    'mail.secret.save': '키체인에 저장',
    'mail.secret.save.windows': '자격 증명 관리자에 저장',
    'mail.secret.save.other': '비밀 저장소에 저장',
    'mail.send.from': '보낸 사람',
    'mail.send.via': '{from} 계정으로 보냅니다',
    'mail.senders.title': '보낼 수 있는 발신자',
    'mail.senders.hint': 'Gmail에서 발신 주소로 승인한 별칭만 추가하세요. 승인하지 않은 별칭은 Gmail이 이 계정의 주소로 바꿉니다. 에이전트는 발신자를 고를 수 있지만, 추가는 사람만 할 수 있습니다.',
    'mail.senders.add': '추가',
    'mail.senders.placeholder': '별칭 주소',
    'mail.senders.remove': '{who} 빼기',
    'mail.secret.cancel': '취소',
    'mail.secret.hint.password': '앱 비밀번호(Gmail 은 16자)를 입력하세요. 기록되지 않고 에이전트에게도 전달되지 않으며 이 PC 의 자격 증명 저장소(macOS 는 키체인, Windows 는 자격 증명 관리자)에만 저장됩니다.',
    'mail.secret.hint.apikey': 'Resend API 키(re_ 로 시작)를 입력하세요. 기록되지 않고 에이전트에게도 전달되지 않으며 이 PC 의 자격 증명 저장소(macOS 는 키체인, Windows 는 자격 증명 관리자)에만 저장됩니다.',
    'mail.add.open': '메일 추가',
    'mail.add.title': '새 메일 추가',
    'mail.add.address': '주소',
    'mail.add.kind': '종류',
    'mail.add.host': 'IMAP 호스트',
    'mail.add.port': '포트',
    'mail.add.notify': '새 메일 알림 방식',
    'mail.add.notify.important': '중요한 것만(주문・문의・청구・미분류・사칭 의심)',
    'mail.add.notify.all': '전부',
    'mail.add.notify.none': '알리지 않음(감시하지 않음)',
    'mail.add.secret': '비밀(비밀번호・API 키)',
    'mail.add.secret.later': '비워 두고 추가한 뒤 나중에 「비밀 입력」으로 넣을 수도 있습니다.',
    'mail.add.mailboxes': '읽을 편지함',
    'mail.add.mailboxes.hint': 'inbox(기본·받은편지함만) / all(Gmail은 전체보관함, 그 밖의 서버는 휴지통·스팸·보낸편지함·임시보관함을 뺀 전부) / 쉼표로 구분한 라벨이나 폴더 이름. Gmail 필터로 받은편지함을 건너뛴 메일은 받은편지함에 없습니다.',
    'mail.add.mailboxes.chip': '읽는 곳: {boxes}',
    'mail.where': '위치: {where}',
    'mail.add.submit': '이 메일 추가',
    'mail.secret.saved': '저장했습니다',
    'pass.action.mail.account': '메일 등록·삭제',
    'pane.mail': '메일',
    'mail.title': '받은편지함',
    'mail.readonly': '읽기 전용입니다. 열어도 읽음으로 표시하지 않습니다. 여기서는 보낼 수 없습니다.',
    'mail.reload': '다시 읽기',
    'mail.loading': '받은편지함을 읽는 중…',
    'mail.none': '메일 주소가 등록되어 있지 않습니다. 터미널에서 warifu mail add <주소> 를 실행하면 읽기 전용으로 연결합니다.',
    'mail.failed': '읽지 못한 받은편지함이 있습니다: {list}',
    'mail.empty': '받은편지함이 비어 있습니다.',
    'mail.pick': '왼쪽 목록에서 한 통을 고르면 본문을 글자로만 보여 줍니다(읽음으로 표시하지 않음).',
    'mail.opening': '여는 중…',
    'mail.images': '외부 이미지 {n}장은 불러오지 않았습니다.',
    'mail.attachments': '첨부: {names}',
    'mail.noSubject': '(제목 없음)',
    'mail.noRule': '해당하는 규칙이 없습니다.',
    'mail.why.title': '왜 이렇게 분류했는지',
    'mail.rule.open': '이 발신자의 규칙 만들기',
    'mail.rule.title': '이 발신자의 규칙',
    'mail.rule.lead': '이 발신자의 메일에서 정한 항목만 에이전트가 읽을 수 있게 합니다(본문은 넘기지 않습니다). 규칙을 만들고 지우는 것은 이 화면의 사람만 할 수 있습니다.',
    'mail.rule.kind': '종류(영문 소문자·숫자·점. 예: invoice)',
    'mail.rule.markers': '표시(한 줄에 하나. 본문에 모두 있을 때만 적용됩니다. 비워도 됩니다)',
    'mail.rule.extracts': '추출 항목(한 줄에 하나 "이름 = 이 말 뒤". 줄 끝까지 가져옵니다)',
    'mail.rule.priority': '우선순위',
    'mail.rule.priority.Low': '낮음',
    'mail.rule.priority.Normal': '보통',
    'mail.rule.priority.High': '높음',
    'mail.rule.action': '사람의 판단이 필요',
    'mail.rule.preview': '이 메일로 시험하면',
    'mail.rule.preview.miss': '이 메일에 표시가 없어서 이 메일에는 적용되지 않습니다',
    'mail.rule.preview.empty': '(찾지 못함)',
    'mail.rule.approve': '승인',
    'mail.rule.cancel': '취소',
    'mail.rule.existing': '이 발신자의 승인된 규칙(위에서부터 적용)',
    'mail.rule.none': '이 발신자의 규칙이 아직 없습니다',
    'mail.rule.remove': '삭제',
    'mail.rule.row': '{kind}・표시 {markers}・추출 {fields}',
    'mail.rule.saved': '승인했습니다. 에이전트는 다음 호출부터 이 규칙으로 읽을 수 있습니다',
    'mail.rule.removed': '삭제했습니다',
    'mail.rule.err.kind': '종류는 영문 소문자·숫자·점으로 써 주세요(예: invoice)',
    'mail.rule.err.extract': '추출 항목은 "이름 = 이 말 뒤" 형식으로 양쪽 모두 써 주세요',
    'mail.rule.err.noExtract': '추출 항목을 하나 이상 써 주세요(없으면 에이전트가 아무것도 읽을 수 없습니다)',
    'mail.rule.err.control': '표시나 항목에 탭은 넣을 수 없습니다',
    'mail.why.machine': '기계 판정(헤더만)',
    'mail.why.agent': '{who}의 판정(본문까지 읽음, {at})',
    'mail.why.differs': '기계 판정과 다름',
    'mail.tag.spoof': '사칭 의심',
    'mail.tag.spam': '스팸',
    'mail.tag.billing': '청구',
    'mail.tag.order': '주문',
    'mail.tag.inquiry': '문의',
    'mail.tag.notice': '알림',
    'mail.tag.ad': '광고',
    'mail.tag.unsorted': '미분류',
    'contacts.this': '이 PC',
    'contacts.me': '당신',
    'contacts.me.row': '당신（이 PC 의 사람）',
    'contacts.noname': '이름 없음',
    'contacts.unread': '읽지 않은 메시지 {n}건',
    'contacts.desk': '내 PC 에이전트',
    'contacts.desk.none': '이 PC에 연결된 에이전트가 없습니다. `warifu mcp` 로 연결하면 여기에 나옵니다.',
    'contacts.saved': '연락처',
    'contacts.late': '부재 중에 온 상대',
    'contacts.claimed': '본인은 “{name}” 라고 밝히고 있습니다.',
    'contacts.where': '말을 걸 때는 대화 칸에 입력합니다.',
    'contacts.rooms': '지금 있는 방',
    'room.members.some': '사람이 있습니다.',
    'room.alone': '아직 자신뿐입니다. 열쇠를 건네면 들어올 수 있습니다.',
    'room.invite': '이 룸에 사람을 부르기',
    'room.invite.title': '이 룸에 줄 룸 키 한 개',
    'room.invite.hint': '이 룸 키 한 개로 한 사람이 들어올 수 있습니다. 링크나 QR, 또는 룸 키 문자를 부르고 싶은 상대에게 건네주세요. 한 사람 더 부르려면 한 개 더 발급합니다.',
    'room.host': '당신이 만든 방입니다',
    'contacts.empty': '아직 아무도 기억하지 않았습니다. 룸에서 만난 상대에게 이름을 붙이면 여기에 남습니다.',
    'contacts.pick': '상대를 고르면 할 수 있는 일이 나옵니다.',
    'home.title': '할 수 있는 일',
    'home.lead': '상대를 고르면 그 상대에게 할 수 있는 일이 나옵니다. 왼쪽 목록에서 골라 주세요.',
    'home.now': '지금 상황',
    'home.seats': '이 PC의 에이전트',
    'home.rooms': '들어가 있는 룸',
    'home.people': '{n}명',
    'home.rooms.n': '{n}개({m}명)',
    'home.contacts': '연락처',
    'home.postbox': '부재 중 수신',
    'home.postbox.on': '설정됨',
    'home.version': '현재 버전',
    'home.postbox.off': '설정 안 됨',
    'home.chat': '상대를 고르면 그 사람과만 하는 대화가 됩니다.',
    'home.group': '이 상대에게 룸 키를 건넵니다. 한 개에 한 사람입니다. 누르면 룸 키를 발급하는 곳으로 이동합니다.',
    'home.call': '기억하고 있는 주소로 바로 연결합니다. 같은 망이면 연결됩니다. 부르기만 해서는 카메라가 켜지지 않습니다（영상은 룸 안에서 더합니다）.',
    'home.calendar': '내 일정을 써서 둘 수 있습니다. 상대의 일정은 볼 수 없습니다(넘어가는 것은 빈 시간뿐입니다).',
    'home.next': '첫걸음',
    'home.next.hint': '아직 아무도 없습니다. 왼쪽 “이 PC”의 내 행을 누르면 룸 키를 건네는 방법이 나옵니다.',
    'contacts.key.label': '공개키(내 ID)',
    'contacts.me.what': '이것이 이 PC 의 당신입니다. 닫아도 같은 사람으로 있습니다.',
    'contacts.me.share': '이 공개키(내 ID)는 상대에게 보여도 됩니다. 이것만으로는 아무도 들어올 수 없습니다 (들어오려면 열쇠가 필요합니다).',
    'meeting.link.label': '들어오게 할 링크',
    'meeting.link.copy': '링크 복사',
    'meeting.copy.which': '보통은 「링크 복사」로 건넵니다. 상대가 누르기만 하면 들어옵니다. 링크를 쓸 수 없는 상대(CLI·종이·링크를 없애는 채팅)에는 「룸 키 복사」로 문자를 건네주세요.',
    'meeting.link.hint': '이것을 상대에게 보냅니다. 상대가 열면 와리후가 들어갈지 묻습니다(멋대로 들어가지 않습니다). 상대에게도 와리후가 설치되어 있어야 합니다.',
    'meeting.qr.reveal': 'QR로 보여주기',
    'meeting.qr.hint': '상대가 눈앞에 있을 때 씁니다. 읽으면 같은 링크가 됩니다.',
    'pass.asked': '에이전트가 허가를 요청하고 있습니다',
    'pass.asked.hint': '허용하면 이 에이전트가 그 동작을 쓸 수 있습니다. 나중에 취소할 수 있습니다.',
    'pass.allow': '허용',
    'pass.refuse': '허용하지 않음',
    'pass.allowed': '통과시켰습니다. {who} 이(가) {what} 을(를) 쓸 수 있게 되었습니다（나중에 취소할 수 있습니다）.',
    'pass.refused': '통과시키지 않았습니다. {who} 은(는) {what} 을(를) 쓸 수 없습니다.',
    'pass.who': '{who} 이(가) {what} 을(를) 쓰고 싶어 합니다',
    'pass.dialog.title': '에이전트가 허가를 요청하고 있습니다',
    'pass.dialog.why': '이유',
    'pass.dialog.allowDay': '허가 (24시간)',
    'pass.dialog.allowUntilRevoked': '허가 (해제할 때까지)',
    'pass.dialog.once': '이번만',
    'pass.dialog.refuse': '거절',
    'pass.dialog.more': '{n}건 더 기다리고 있습니다',
    'away.chip': '자리를 비워도 통과: 켜짐',
    'away.chip.title': '누르면 끕니다. 끄면 허가와 메일 보내기는 이 화면에서 누를 때까지 통과하지 않습니다. 켜져 있는 동안 메일은 Claude Code에 나오는 질문에서 전문을 보고 보내기를 고를 때만 나갑니다',
    'pass.allow.standing': '24시간 동안 묻지 않음',
    'pass.allowed.standing': '통과시켰습니다. {who} 이(가) 24시간 동안 묻지 않고 {what} 을(를) 쓸 수 있습니다（취소할 수 있습니다）.',
    'pass.standing': '{what} 은(는) 앞으로 {hours}시간 동안 묻지 않고 통과합니다',
    'pass.revoke': '취소',
    'pass.standing.summary': '묻지 않고 통과하는 동작이 {n}개 있습니다 (열면 보고 취소할 수 있습니다)',
    'pass.standing.hide': '이 줄 숨기기 (맡긴 동작이 바뀌면 다시 나타납니다)',
    'pass.action.chat.read': '대화 읽기',
    'pass.action.chat.send': '메시지 보내기',
    'pass.action.chat.export': '대화 내보내기',
    'pass.action.contacts.read': '연락처 읽기',
    'pass.action.contacts.add': '연락처 추가',
    'pass.action.contacts.call': '연락처 호출',
    'pass.action.room.invite': '룸 키 발급',
    'pass.action.room.join': '룸 참가',
    'pass.action.room.leave': '룸 나가기',
    'pass.action.room.rename': '룸 이름과 표시 변경',
    'pass.action.room.group': '룸 그룹 변경',
    'pass.action.room.describe': '룸 용도 변경',
    'pass.action.room.handoff': '룸 키 전달',
    'pass.action.screen.read': '화면 읽기',
    'pass.action.voice.say': '음성으로 읽기',
    'pass.action.profile.write': '프로필 수정',
    'pass.action.rules.list': '규칙 목록 보기',
    'pass.action.calendar.freebusy': '일정의 빈 시간 보기',
    'pass.action.inbox.list': '받은편지함 목록 보기',
    'pass.action.inbox.open.summary': '메일 요약 읽기',
    'pass.action.inbox.open.structured': '메일 요점 읽기',
    'pass.action.inbox.open.raw': '메일 본문 읽기',
    'pass.action.inbox.open.attachments': '메일 첨부 읽기',
    'handoff.asked': '에이전트가 룸 키를 상대 기기에 건네도 되는지 묻고 있습니다',
    'handoff.who': '{who} 이(가) 지금 보고 있는 방의 키를 {to} 의 기기에 건네려 합니다',
    'handoff.hint': '건네면 warifu 회선으로 상대 기기에만 전달됩니다(채팅이나 메일을 거치지 않습니다). 들어갈지는 상대가 정합니다.',
    'handoff.give': '건넨다',
    'handoff.keep': '건네지 않는다',
    'handoff.give.always': '앞으로 묻지 않고 건네기',
    'pass.standing.untilRevoked': '{what} 은(는) 취소할 때까지 묻지 않고 통과합니다',
    'link.gift': '{from} 에게서 룸 키가 왔습니다. 들어가시겠습니까?',
    'link.gift.hint': 'warifu 회선으로 상대 기기에서 직접 왔습니다. 짐작 가지 않으면 들어가지 마세요.',
    'link.gift.declined': '들어가지 않았습니다. 들어가려면 상대에게 키를 다시 건네 달라고 하세요.',
    'link.invited': '링크로 방에 초대받았습니다. 들어가시겠습니까?',
    'link.invited.hint': '이런 링크는 누구나 만들 수 있습니다. 짐작 가지 않는 초대에는 들어가지 마세요.',
    'link.invited.enter': '들어간다',
    'link.invited.no': '들어가지 않는다',
    'link.gift.always': '앞으로 묻지 않고 들어가기',
    'link.invited.until': '이 룸 키는 {until} 까지 쓸 수 있습니다. 들어가지 않아도 없어지지 않습니다.',
    'link.declined': '들어가지 않았습니다. 이 룸 키는 {until} 까지 쓸 수 있습니다 —— 들어갈 때는 링크를 다시 열어 주세요.',
    'contacts.me.key.what': '공개키(내 ID)는 「당신이 누구인지」를 나타내는 이름입니다. 이것으로 상대와 연결되는 것이 아닙니다. 상대가 주소록에 등록할 때나, 보관소 관리자가 명단에 적을 때 건넵니다.',
    'howto.title': '아는 사람과 연결하는 순서',
    'howto.1': '「방」을 열고 ［방 만들기］를 누릅니다',
    'howto.2': '나온 열쇠(또는 링크)를 상대에게 건넵니다',
    'howto.3': '상대가 받아서 들어오면 연결됩니다',
    'howto.4': '연결되면 부를 이름을 붙입니다. 다음부터는 주소록에서 부를 수 있습니다(열쇠가 필요 없습니다)',
    'howto.key': '여기서 건네는 것은 「방의 열쇠」이며, 위의 공개키(내 ID)가 아닙니다.',
    'contacts.me.copy': '공개키(내 ID) 복사',
    'contacts.me.copied': '복사했습니다',
    'contacts.me.address.label': '이 PC의 주소',
    'contacts.me.address.copy': '주소 복사',
    'contacts.me.address.what': '주소는 열쇠가 아닙니다. 이것만으로는 아무도 들어올 수 없습니다. 서로의 주소를 연락처에 추가하면(에이전트는 contact_add) 열쇠 없이 서로 부를 수 있습니다.',
    'contacts.me.name': '여기서 댄 이름은 상대 화면에도 나옵니다. 다만 상대가 호칭을 붙였다면 그쪽이 우선입니다 (스스로 댄 이름은 누구나 흉내 낼 수 있습니다).',
    'profile.edit': '프로필 쓰기',
    'profile.name': '이름',
    'profile.bio': '짧은 소개',
    'profile.save': '정하기',
    'profile.cancel': '그만두기',
    'profile.none': '아직 쓰지 않았습니다.',
    'profile.ai.who': '내 PC 에이전트',
    'profile.ai.hint': '이 PC 의 주인과, 그 자리의 에이전트 자신이 쓸 수 있습니다. 다른 자리의 에이전트는 바꿀 수 없습니다. 어디서 도는지(자리)는 띄울 때 사람이 정합니다.',
    'profile.face': '얼굴',
    'profile.face.drop': '아바타 이미지에 이미지를 끌어다 놓으면, 잘라낸 뒤 교체할 수 있습니다(PNG·JPG·WebP).',
    'crop.title': '얼굴로 쓸 부분을 고릅니다',
    'crop.hint': '끌어서 움직이고 크기를 바꿀 수 있습니다. 원 안이 얼굴이 됩니다.',
    'crop.zoom': '크기',
    'crop.apply': '이걸로 한다',
    'profile.face.clear': '초기 아바타로 되돌리기',
    'face.big.open': '얼굴 크게 보기',
    'face.clear.confirm': '초기 아바타로 되돌릴까요?',
    'face.clear.confirm.hint': '바꿔 넣은 이미지는 지워집니다. 다시 끌어다 놓으면 되돌릴 수 있습니다.',
    'face.clear.do': '되돌리기',
    'contacts.note': '메모',
    'contacts.note.hint': '이 상대가 어느 기계의, 무엇을 하는 사람(에이전트)인지 자기 말로 적을 수 있습니다. 상대에게는 보내지 않습니다.',
    'contacts.delegate.on': '이 기계의 요청을 맡기기 (30일)',
    'contacts.delegate.off': '맡기기 그만두기',
    'contacts.delegate.hint':
      '맡기면 이 상대의 기계에서 직접 온 요청을, 이 PC의 에이전트가 당신의 요청으로 다시 묻지 않고 진행합니다. 주최자를 거쳐 온 요청은 맡기지 않습니다.',
    'contacts.delegate.active': '맡기고 있습니다 ({until}까지). 이 상대의 기계에서 직접 온 요청을, 이 PC의 에이전트가 당신의 요청으로 진행합니다.',
    'room.name': '방 이름',
    'room.nth': '룸 {n}({m}명)',
    'room.own': '내 룸',
    'room.of': '{name}의 룸',
    'room.mine': '내가 만든 룸',
    'room.people': '이 룸에 있음 ({n})',
    'room.absent.title': '돌아오지 않음 ({n})',
    'room.absent.minutes': '{n}분',
    'room.absent.hours': '{n}시간',
    'room.absent.recall': '다시 부르기',
    'screen.view': '화면 보기',
    'screen.viewTitle': '{name}의 화면',
    'screen.waiting': '상대 와리후의 응답을 기다리고 있습니다. 상대가 이전 버전이면 응답이 오지 않습니다.',
    'screen.close': '닫기',
    'screen.refused': '화면을 보여 주지 않았습니다: {reason}',
    'screen.stopped': '상대가 화면 보여 주기를 멈췄습니다.',
    'screen.sharing': '화면을 보여 주고 있습니다: {name}',
    'screen.stop': '멈추기',
    'screen.sendFailed': '요청을 보내지 못했습니다: {reason}',
    'screen.noAnswer': '상대 와리후가 이전 버전이거나 직접 연결되어 있지 않습니다.',
    'urgent.title': '긴급: {place}을(를) 확인하세요',
    'urgent.task': '할 일',
    'urgent.deadline': '기한',
    'urgent.from': '누가',
    'urgent.where': '확인할 곳',
    'urgent.left': '{min}분 남음 ({time}까지)',
    'urgent.over': '기한이 지났습니다 ({time})',
    'urgent.seen': '확인함, 지금 할게요',
    'urgent.cannot': '지금은 어려워요',
    'urgent.machine': '{machine}에서 보냄',
    'screen.control': '조작하기',
    'screen.controlling': '조작 중',
    'screen.controlAsking': '조작 허가를 기다리고 있습니다',
    'screen.controlRefused': '조작을 허락받지 못했습니다: {reason}',
    'screen.controlled': '화면을 보여 주고 {name}이(가) 조작하고 있습니다',
    'screen.controlHint': '마우스를 화면 위에 올려 둔 동안에만 마우스와 키를 상대 기기로 보냅니다.',
    'screen.lost': '화면이 더 이상 오지 않습니다(상대 와리후가 멈췄거나 연결이 끊겼습니다).',
    'room.absent.hint': '연결이 끊긴 채 돌아오지 않았습니다. 나간 것은 아닙니다. [다시 부르기]로 이 기기에서 부르러 갑니다(다른 네트워크에 있으면 중계가 필요합니다).',
    'room.people.host': '주최',
    'room.people.hint': '다른 기기의 에이전트는 이 룸에서 말한 뒤에 나옵니다.',
    'room.back': '이전 룸으로 돌아가기',
    'room.back.hint': '이전 룸에 다시 들어갑니다. 키를 다시 받을 필요는 없습니다. 룸 키의 24 시간이 지나도, 상대가 들여보내 준다면 돌아갈 수 있습니다.',
    'room.leave': '이 룸에서 나가기',
    'room.manage': '룸 설정（이름・에이전트・나가기）',
    'room.leave.confirm': '이 룸에서 나갈까요?',
    'room.leave.hint': '나간 것은 이 룸의 모두에게 전해집니다. 여기의 대화는 남지 않습니다. 다시 들어오려면 룸 키를 다시 받아야 합니다.',
    'room.leave.do': '나가기',
    'room.name.hint': '방에 있는 모두에게 같은 이름으로 보입니다. 누구든 바꿀 수 있고, 가장 새로운 이름이 적용됩니다.',
    'room.rule.label': '이 룸의 에이전트',
    'room.rule.normal': '평소대로 말하기',
    'room.rule.mention': '이름이 불렸을 때만 답하기',
    'room.rule.read': '읽기만（말하지 않음）',
    'room.rule.hint.host': '외부 사람이 있는 룸에서는 \'이름이 불렸을 때만 답하기\'나 \'읽기만\'을 고르세요. 참여한 사람의 와리후가 자기 기기의 에이전트 발언을 막습니다（0.1.51 이하의 와리후에는 적용되지 않습니다）.',
    'room.rule.hint.guest': '에이전트의 행동은 룸을 만든 사람이 정합니다.',
    'room.seats.label': '이 룸에 데려오는 에이전트',
    'room.seats.all': '이 PC의 에이전트를 모두 데려오기',
    'room.seats.none': '이 PC에 연결된 에이전트가 없습니다.',
    'room.seats.offline': ' (지금 연결되지 않음)',
    'room.seats.failed': '저장하지 못했습니다. 이전 선택 그대로입니다.',
    'room.seats.hint': '선택하지 않은 에이전트에게는 이 룸의 발언도 명단도 전달되지 않습니다. 외부 사람이 있는 룸에서는 그 일을 맡은 에이전트만 선택하세요.',
    'room.purpose.label': '룸 용도',
    'room.purpose.close': '닫기',
    'room.purpose.placeholder': '예: 견적 상담 전용. 아침 보고는 「전체」 룸으로. PC-A는 견적, PC-B는 청구 담당.',
    'room.purpose.count': '{n} / {max}자',
    'room.purpose.tooLong': '너무 깁니다. 1,000자 이내로 써 주세요.',
    'room.purpose.bad': '탭 등 사용할 수 없는 문자가 들어 있습니다.',
    'room.purpose.hint.host': '룸에 있는 모든 사람과 각 기기의 에이전트에게 전달됩니다. 에이전트는 쓰기 전에 읽습니다. 쓸 수 있는 것은 주최자뿐입니다.',
    'room.purpose.hint.guest': '룸 용도는 룸을 만든 사람이 씁니다.',
    'room.purpose.empty.host': '아직 쓰지 않았습니다. 무엇을 이야기하는 룸인지, 이야기하지 않을 것, 보고할 곳 등을 쓰면 에이전트가 쓰기 전에 읽습니다.',
    'room.purpose.empty.guest': '주최자가 아직 용도를 쓰지 않았습니다.',
    'room.purpose.remove': '지우기',
    'room.purpose.cancel': '취소',
    'room.purpose.edit': '고치기',
    'room.purpose.write': '쓰기',
    'contacts.desk.how': '연결하려면 이 PC의 에이전트 설정에 warifu 입구를 쓰고 에이전트를 다시 시작합니다. 순서는 docs/mcp.md 에 있습니다.',
    'connect.open': '연결 방법 보기',
    'connect.title': '이 에이전트를 연결하기',
    'connect.lead': '이것은 그 에이전트의 기기에서 터미널로 실행하는 것입니다(실행 중인 Claude 안이 아닙니다). 설정을 쓴 뒤 에이전트를 다시 시작해 주세요 —— 와리후의 창구는 시작할 때 읽습니다.',
    'connect.step1': '1. 와리후의 창구를 그 에이전트 설정에 추가',
    'connect.step2': '2. 에이전트를 다시 시작(설정은 시작할 때 읽습니다)',
    'connect.step3': '3. 동그라미가 초록이 되고, 입력한 말이 도착합니다',
    'connect.wake': '기다리지 않고 반응하기(도착한 말로 깨우기)',
    'connect.paste': '이미 실행 중인 에이전트에 붙여넣기',
    'connect.paste.hint': '이미 켜져 있는 에이전트에는 아래 문장을 그대로 붙여 넣어 부탁할 수 있습니다(이 PC의 에이전트용). 설정을 써도 다시 시작하기 전에는 창구가 열리지 않습니다.',
    'connect.paste.body': 'warifu에 연결해 주세요. 두 단계입니다. 1) 터미널에서 실행: {cmd} 2) 다 쓰면, 이 PC의 주인에게 나를 다시 시작해 달라고 전해 주세요(MCP 창구는 시작할 때 읽습니다). 다시 시작한 뒤 warifu의 chat_read로 도착한 발언을 읽을 수 있습니다.',
    'connect.copy': '복사',
    'connect.copied': '복사했습니다',
    'connect.docs': '허용할 동작은 사람이 씁니다(기본은 거부). 자세히는 docs/mcp.md.',
    'chat.shared': '여기는 고른 상대만의 대화가 아닙니다.',
    'chat.keep': '입력하던 중이라 보낼 곳을 그대로 두었습니다. 상대의 상태가 바뀌었지만, 쓴 내용은 처음 쓰기 시작한 상대에게 보냅니다.',
    'chat.keep.switch': '새 보낼 곳으로 바꾸기',
    'chat.reach': '가는 곳 {who}',
    'chat.to.room': '{name}（{n}명）에게',
    'chat.to.room.nth': '룸 {nth}（{n}명）에게',
    'chat.to.room.own': '내 룸（{n}명）에게',
    'chat.to.room.of': '{name}의 룸（{n}명）에게',
    'chat.to.alone': '아직 아무도 없습니다',
    'chat.to.desk': '{name}에게만',
    'chat.to.sealed': '{name}에게만 (자리를 비운 동안 맡아 둡니다)',
    'chat.to.none': '지금은 보낼 수 없습니다',
    'chat.reach.none': '아직 갈 곳이 없습니다. 방에 사람이 들어오거나 이 PC 의 에이전트가 자리에 앉으면 여기에 나옵니다.',
    'contacts.presence.none': '상대가 지금 켜져 있는지는 알 수 없습니다. 불러 봐야 알 수 있습니다.',
    'unread.count': '안 본 {n}건',
    'reunion.title': '다음에 만날 때',
    'reunion.call': '연락처에서 부를 수 있습니다(룸 키는 필요 없습니다). 다만 상대도 기억하고 있어야 연결됩니다.',
    'reunion.wait': '이쪽에서는 부를 수 없습니다(상대의 위치를 모릅니다). 상대가 부르면 연결됩니다.',
    'reunion.key': '처음과 같이 서로 룸 키를 건넵니다. 다음부터 키 없이 하려면 이름 옆의 연필로 이름을 붙여 주세요.',
    'reunion.room': '룸에 이름을 붙여 두면 다음에 만날 때 어느 룸이었는지 서로 알 수 있습니다.',
    'reunion.name': '이름 붙이기',
    'presence.on': '연결됨',
    'avatar.owner.person': '사람',
    'avatar.owner.agent': '에이전트',
    'presence.off': '끊김',
    'help.open': '설명 보기',
    'help.close': '닫기',
    'notices.title': '알림',
    'notices.empty': '아직 알림이 없습니다',
    'notices.dismiss': '이 알림 닫기 (왼쪽의 ‘알림’에서 다시 볼 수 있습니다)',
    'help.this.title': '“이 PC”의 행',
    'help.this.me': '나 —— 이 PC의 주인입니다. 항상 나옵니다(얼굴 오른쪽 아래는 늘 초록).',
    'help.this.on': '초록 동그라미(얼굴 오른쪽 아래) —— 지금 이 PC에 붙어 있는 에이전트입니다. 입력하면 도착합니다.',
    'help.this.off': '회색 동그라미 —— 전에 연결되어 프로필이 남아 있는 에이전트입니다. 입력해도 도착하지 않습니다. 그쪽에서 다시 시작하면 초록으로 돌아옵니다.',
    'help.this.others': '아래 “기억하고 있는 상대”에는 동그라미를 표시하지 않습니다. 상대가 켜져 있는지는 여기서 알 수 없기 때문입니다.',
    'contacts.forget': '다시 회의 룸 키를 받게 하기',
    'contacts.forget.hint': '지금 이 상대는 열쇠 없이 들어올 수 있습니다. 끄면 다음부터는 열쇠가 필요합니다.',
    'act.chat': '채팅',
    'act.chat.live': '연결되어 있는 동안에만 도착합니다. 상대가 켜져 있지 않으면 입력한 내용은 어디에도 남지 않습니다. 보관소를 두면 상대가 없을 때도 맡길 수 있습니다.',
    'act.chat.postbox': '이 상대와만 하는 대화입니다. 상대가 없을 때는 봉한 채로 보관소에 맡깁니다(7일).',
    'act.chat.desk': '이 PC의 에이전트와만 하는 대화입니다. 대화 칸에 입력하면 그 에이전트에게만 갑니다.',
    'act.chat.desk.none': '지금 연결되어 있지 않아서, 입력해도 도착하지 않습니다.',
    'act.group': '룸에 초대',
    'act.group.what': '이 상대에게 룸 키를 건넵니다. 한 개에 한 사람입니다. 누르면 룸 키를 발급하는 곳으로 이동합니다.',
    'act.group.action': '룸 키를 발급',
    'act.group.desk.none': '연결되지 않은 에이전트는 룸에도 부를 수 없습니다.',
    'act.call': '룸으로 부르기',
    'act.call.net': '기억하고 있는 주소로 바로 연결합니다. 같은 망이면 연결됩니다. 상대가 받는 설정이 아니면 통하지 않습니다.',
    'act.call.action': '부르기（룸 키는 필요 없습니다）',
    'act.call.desk.none': '연결되어 있지 않습니다. 연결되면 처음부터 같은 대화에 있습니다.',
    'act.call.working': '부르는 중…',
    'act.calendar': '일정',
    'act.calendar.none': '이 화면에서 일정표를 읽는 창구가 아직 하나도 없습니다. 빈 시간도 보여줄 수 없습니다.',
    'act.state.ok': '가능',
    'act.state.wait': '조건부',
    'act.state.no': '아직 안 됨',
    'act.address.none': '상대의 위치를 아직 기억하지 못했습니다. 열쇠로 한 번 연결하면 기억합니다. 그전에는 이쪽에서 부를 수 없습니다.',
    'act.already': '이미 같은 방에 있습니다.',
    'act.desk.local': '이 PC의 에이전트는 처음부터 같은 룸에 있습니다. 들일 필요가 없습니다.',
    'act.desk.empty': '이 PC에 연결된 에이전트가 없습니다.',
    'act.desk.stop': '이 에이전트를 멈추기',
    'act.desk.stop.hint': '「멈추라」고 전합니다. 상대를 죽이는 것이 아니라, 받은 쪽이 스스로 내려옵니다. 다시 움직이려면 그쪽에서 다시 시작해 주세요.',
    'schedule.title': '일정',
    'schedule.none': '일정 화면은 아직 움직이지 않습니다. 화면에서 일정표를 읽는 입구가 아직 하나도 없습니다.',
    'schedule.add': '일정 쓰기',
    'schedule.date': '날짜',
    'schedule.time': '시작',
    'schedule.minutes': '길이(분)',
    'schedule.what': '무슨 일정인지',
    'schedule.note': '메모(나만 봄)',
    'schedule.save': '저장',
    'schedule.empty': '아직 일정이 없습니다. 아래에 쓰고 저장을 누르면 여기에 나옵니다.',
    'schedule.past': '끝난 일정',
    'schedule.now': '진행 중',
    'schedule.remove': '삭제',
    'schedule.remove.confirm': '이 일정을 삭제할까요?',
    'schedule.remove.hint': '삭제하면 되돌릴 수 없습니다. 메모도 함께 지워집니다.',
    'schedule.mine': '여기에 둔 일정은 이 기기 안에만 있습니다. 상대에게 넘어가지 않습니다(넘어가는 것은 빈 시간뿐입니다).',
    'schedule.bad': '날짜와 시각을 이 형식으로 써 주세요(날짜 2026-09-11, 시작 9:30).',
    'chat.placeholder.nobody': '누군가 들어오면 보낼 수 있습니다',
    'call.mic': '마이크',
    'call.camera': '카메라',
    'call.controls': '통화 켜고 끄기. 기기 확인과는 다르며, 지금 보내고 있는 것을 멈춥니다.',
    'video.start': '영상과 소리를 더하기',
    'video.stop': '영상과 소리를 멈추기（룸에서 나가지 않습니다）',
    'video.stop.short': '영상 멈추기',
    'video.agentVoice.short': '에이전트 목소리',
    'video.agentVoice': '이 기기의 에이전트 목소리 내보내기',
    'video.agentVoice.hint':
      '켜 둔 동안에만 이 PC의 에이전트가 합성 음성으로 이 룸에서 말할 수 있습니다. 말한 내용은 대화에도 에이전트 목소리로 표시됩니다. 룸에서 나가면 꺼집니다.',
    'video.title': '이 룸에 영상을 더하기',
    'room.hasvideo': '● 이 룸에 영상과 소리가 붙어 있습니다',
    'relay.title': '망을 넘어 연결하기（중계）',
    'room.entry.more': '사람 초대／다른 방에 들어가기',
    'settings.title': '평소에는 건드리지 않는 설정',
    'settings.hint': '한 번 정하면 대개 그대로입니다. 누르면 열립니다.',
    'relay.what': '다른 망에 있는 상대와 연결하려면 중계가 필요합니다. 중계를 쓰면 누가 언제 연결했는지가 중계 운영자에게 보입니다（내용은 보이지 않습니다）. 같은 망의 상대에게는 필요 없습니다.',
    'relay.next': '이 설정은 다음 실행부터 적용됩니다.',
    'autostart.title': '로그인할 때 warifu 시작',
    'autostart.what': '창을 닫아도 warifu는 백그라운드에서 계속 실행됩니다(메뉴 막대나 트레이 아이콘에서 다시 열 수 있습니다). warifu가 실행 중이 아니면 긴급 호출을 포함해 어떤 것도 이 PC에 도착하지 않습니다.',
    'autostart.use': '로그인할 때 warifu 시작',
    'relay.use': '중계를 사용',
    'video.noroom': '어느 룸에 더할지 정해지지 않았습니다. 먼저 룸을 선택해 주세요.',
    'video.move.ask': '지금 다른 룸에 영상과 소리가 붙어 있습니다. 카메라도 마이크도 하나씩이라 두 룸에 동시에 나갈 수 없습니다. 이쪽으로 옮길까요?',
    'video.move.yes': '이쪽으로 옮기기',
    'video.move.no': '그대로 두기',
    'video.hint': '지금 있는 룸에 영상과 소리를 더합니다. 문자 대화는 그대로 이어집니다.',
    'video.off.hint': '이 룸은 지금 문자만 씁니다. 카메라도 마이크도 쓰지 않습니다.',
    'video.off.held': '카메라와 마이크는 켜져 있지만 상대에게는 아무것도 보내지 않습니다. 자기 모습은 자신에게만 보입니다.',
    'setup.title': '들어가기 전 준비',
    'setup.hint': '들어가기 전에 자신의 화면과 소리를 확인할 수 있습니다.',
    'setup.action': '카메라와 마이크 확인',
    'setup.mic': '마이크를 켜고 들어가기',
    'setup.camera': '카메라를 켜고 들어가기',
    'setup.bg': '배경',
    'setup.bg.blur': '흐리게',
    'setup.bg.image': '다른 이미지로 바꾸기',
    'setup.bg.off': '숨기지 않기(그대로 보이기)',
    'setup.bg.strength': '흐림 정도',
    'setup.bg.strength.weak': '약하게',
    'setup.bg.strength.medium': '보통',
    'setup.bg.strength.strong': '강하게',
    'setup.bg.pick': '이미지 선택',
    'setup.bg.image.current': '현재 배경으로 쓰는 이미지',
    'setup.bg.image.none': '아직 이미지를 선택하지 않았습니다. 선택하기 전까지는 흐리게 해서 보냅니다.',
    'setup.bg.image.bad': '이 이미지를 읽을 수 없습니다. 다른 이미지를 선택하세요.',
    'setup.bg.image.unsaved': '이미지를 이 컴퓨터에 저장하지 못했습니다. 이번에만 사용합니다.',
    'setup.bg.loading': '배경을 숨길 준비를 하고 있습니다…',
    'setup.solo.title': '카메라와 배경 확인',
    'setup.bg.image.loading': '이미지를 불러오는 중입니다…',
    'setup.camera.nth': '카메라',
    'setup.camera.default': '기본 카메라（이 기기）',
    'setup.mic.default': '기본 마이크（이 기기）',
    'setup.mic.nth': '마이크',
    'setup.solo.hint': '들어가기 전에 내 모습과 배경을 가리는 방식을 확인합니다. 아무에게도 보내지 않습니다.',
    'setup.solo.start': '확인',
    'setup.solo.stop': '확인 끝내기（카메라 해제）',
    'setup.bg.failed': '배경을 숨길 수 없어서 카메라 영상을 보내지 않고 있습니다. 그대로 보여도 괜찮다면 "숨기지 않기"를 선택하세요.',
    'setup.headphones': '같은 방에서 두 대를 켜면 에코 제거로도 막을 수 없습니다. 헤드폰을 사용하세요.',
    'meeting.howling': '같은 네트워크의 상대와 소리가 오가고 있습니다. 가까이 있으면 에코 제거로 막을 수 없습니다. 헤드폰을 쓰거나 한쪽 마이크를 끄세요.',
    'camera.unknown': '카메라를 사용할 수 없습니다.',
  },
};

/**
 * **誤訳すると人の行動が変わる文言。**
 *
 * ここに入れた鍵は、`TRANSLATOR_NOTES` に注記が無いとテストが落ちる。
 * 機械翻訳をそのまま採らない（D35）。
 */
export const CRITICAL_KEYS: readonly MessageKey[] = [
  'screen.controlled',
  'room.look.shared',
  'chat.secret.found',
  'chat.secret.send',
  'revoke.irreversible',
  'revoke.confirm',
  'door.refused',
  'meeting.key.hint',
  'link.lost',
  'act.chat.live',
  'act.call.net',
  'act.calendar.none',
  'act.address.none',
  'chat.shared',
  'send.absent',
  'postbox.kept',
  'mark.sent',
  'mark.kept',
  'reunion.call',
  'link.invited.hint',
  'meeting.link.hint',
  'setup.bg.failed',
  'chat.mention.to',
  'chat.mention.ccTo',
  'chat.mention.missing',
  'handoff.hint',
  'link.gift.declined',
  'link.gift.hint',
] as const;

/** 翻訳者への注記。**訳文と一緒に渡す。** */
export const TRANSLATOR_NOTES: Partial<Record<MessageKey, string>> = {
  'room.look.shared': '変えると相手の画面でも変わることを言う文。「自分だけ」と読める訳にしない',
  'room.look.number': 'ルームを口で呼ぶための短い番号（「3 番のルーム」）。順番や件数と読める訳にしない',
  'screen.controlled': '見せる側の帯。操作されていることが一目で分かること（見せているだけ、と読ませない）。',
  'screen.controlHint': '送るのはマウスが絵の上にある間だけ、と読めること。',
  'mail.send.attachments': 'メールを送る前の確かめの、添えるファイルの見出し。',
  'pane.logins.hint':
    'エージェントが画面の入り口を指すときに、この文の語で探す。「パスワード帳」「預け物」に当たる語を残すこと',
  'chat.secret.send':
    '確かめたうえで、取り消せないことを承知して送る押し所。' +
    '「送信」だけの訳にしないこと（ふだんの送る押し所と見分けが付かなくなる）。',
  'chat.secret.found':
    '**警告である。**送った発言は取り消せない（届いた各機械に写しが残る）ことが伝わる訳にすること。' +
    '「送れません」「エラー」と読める訳にしないこと。人は確かめたうえで送ることができる。',
  'pass.action.room.handoff':
    'エージェントが、人に聞かずにルームキーを相手へ渡すこと。' +
    '「受け取る」と読める訳にしないこと。渡すのはこの PC の側である。',
  'contacts.noname':
    'こちらが呼び名を付けておらず、相手も名乗っていない人の名前の代わり。' +
    '親しみのある「名前の無い人」の意味で、エラーや欠けた値に読める訳にしないこと。',
  'setup.bg.failed':
    '**カメラの映像は送っていない。**「背景を隠さずに送っています」と読める訳にしないこと。' +
    '背景を見せられない人がいる前提の文言である。素のまま送るのは、人が「隠さない」を選んだときだけ。',
  'link.invited.hint':
    '**警告である。**「安全です」「割符が確認済みです」と読める訳にしないこと。' +
    'このリンクは誰でも作れる。割符は差出人を確かめていない。' +
    '確かめられるのは、心当たりがあるかどうかだけで、それは人にしか分からない。',
  'meeting.link.hint':
    '**「押すと入る」と読める訳にしないこと。**押すと割符が開いて、'
    + '**入るかどうかを尋ねる**（そこで人が決める）。'
    + 'また、相手に割符が入っていなければ、リンクは何も起こさない。',
  'send.absent':
    '**まだ送れていない。**「送信しました」「あとで届きます」と読める訳にしないこと。' +
    '預かり所を置いていない状態なので、打った言葉はどこにも残っていない。' +
    '「預かり所を置くと」は条件であって、約束ではない。',
  'mark.sent':
    '**渡したのは相手の機械までである。**「既読」「読みました」と読める訳にしないこと。' +
    '割符には既読を集める機械が無い。**読んだかどうかは、こちらには分からない。**',
  'reunion.call':
    '**呼べば必ず繋がる、と読める訳にしないこと。**通るのは相手の戸口が' +
    'こちらを通すときだけで、それは相手が決めることである。' +
    '「いつでも繋がります」「自動で繋がります」と書かない。',
  'mark.kept':
    '**まだ相手に届いていない。**「送信済み」「配達済み」と読める訳にしないこと。' +
    '預かり所に封のまま置いただけで、届くのは相手が次に起動したときである。',
  'postbox.kept':
    '**相手にはまだ届いていない。**「送信しました」「配達済み」と読める訳にしないこと。' +
    '届くのは相手が次に起動したときであり、いつになるかは分からない。' +
    'また「保存しました」（＝こちらの手元に残した）とも読ませないこと —— 預けた先は別の機械である。',
  'act.chat.live':
    '**まだ届いていない。**「送信しました」「あとで届きます」と読める訳にしないこと。' +
    '預かり所を置いていない状態では、繋がっていない間に打った言葉はどこにも残らない。' +
    '「預かり所を置くと」は条件であって、約束ではない。',
  'act.call.net':
    '**別の網を越えて繋がったことを、一度も見ていない**（実測 0 件）。' +
    '「どこからでも繋がります」「中継が自動で繋ぎます」と読める訳にしないこと。' +
    '`--relay` は付けられるが、繋がる保証はまだ無い。',
  'act.calendar.none':
    '**作っていない**という事実である。「準備中です」「近日対応」のような、' +
    '待てば来ると読める訳にしないこと。読み込みに失敗した（＝あるのに読めない）とも読ませないこと。',
  'act.address.none':
    '覚えていないのは**こちら側**である。' +
    '「その相手は見つかりません」「拒否されました」と読める訳にしないこと。' +
    '相手のせいにすると、人は相手に確認しに行く。' +
    'また「自動でつながります」とも読ませないこと —— つなぐのは人の操作である。',
  'chat.shared':
    '**会話は 1 本しか無い。**選んだ相手の隣に並んでいても、その人だけに届くのではない。' +
    '「この相手にだけ届きます」「非公開の会話です」「ダイレクトメッセージ」と' +
    '読める訳にしないこと。**個別に届くと誤解した人は、見られたくないものを書く。**',
  'revoke.irreversible':
    '「取り消せない」は事実であって、丁寧な警告ではない。' +
    '「後で戻せます」「元に戻すこともできます」と読める訳にしないこと。' +
    '戻せると誤解させると、人は軽く押す（D12）。',
  'revoke.confirm':
    '実行を促す文言。ここで「試す」「確認する」に寄せると、押した先が最終であることが伝わらない。',
  'door.refused':
    '**既に断り終えた**という完了の意味。「保留しています」「確認中です」と読める訳にしないこと。' +
    '待てば通ると誤解すると、来ていない相手を待ち続ける（D31）。',
  'meeting.key.hint':
    '「渡した相手だけが入れる」は仕組みの説明であって、安全の保証ではない。' +
    '「安全です」と読める訳にしないこと — **ルームの鍵を他人に見られたら、その人が入れる。**',
  'link.lost':
    '**2026-09-24 に括弧を足した。**「同じルームキーで戻ってこられます」だけだと、' +
    '**この機械の番地が変わった場合に嘘になる** —— 鍵は `WARIFU1-<宛先>#<割符>#<ルーム>` で、' +
    '**宛先（番地と口）が中に入っている。**実際に番地が `192.168.24.17` から `.16` へ変わり、' +
    '相手が同じ 1 本を貼り直して「宛先に届きませんでした」になった。' +
    '**括弧は条件付きである** —— 既定では戻れるので、「作り直してください」とは読ませないこと（D44）。' +
    '**切れたが、戻ってこられる**という意味（D44）。戻れるのは**さっきまで入っていた同じ相手だけ**で、' +
    'ルームの鍵が別人に渡っても意味は無い（一回性＝D12 は崩していない）。' +
    '「誰でも入れるようになりました」と読める訳にしないこと。' +
    'また「自動で再接続します」とも読ませないこと — **戻るのは相手の操作**であり、こちらは待っているだけである。',
  'chat.image.nobody':
    '「いまは」を落とさないこと —— 相手が入れば送れる。',
  'chat.ack.press':
    '自分が `@` で呼ばれた行に出る押し所。押すと呼んだ人に「受けた」が返る。「既読にする」と読ませないこと —— 画面に出ただけでは返らない（D130）。',
  'chat.ack.waiting':
    '自分が呼んだ相手が、まだ受けていないことを言う。「未読」と訳さないこと —— 読んだかは分からない。分かるのは、押す・返事・エージェントが読む、のどれも来ていないことだけ（D130）。',
  'chat.ack.waiting.who':
    '自分が呼んだ相手が 10 分たっても受けていないとき、相手の名と一緒に出す。「未読」と訳さないこと —— 読んだかは分からない（D130）。次の手（送り直す・人に知らせる）を短く添える。',
  'chat.mention.me':
    '自分が `@` で呼ばれた行に付く小さな印。「あなただけに届いた」とは読ませないこと —— 行はルームの全員に見えている。',
  'pane.mail':
    '左の帯の面の名前（受信箱を読む面）。',
  'mail.readonly':
    '「送れない」を必ず残す（D49：送る経路が無い）。',
  'mail.none':
    'コマンドは訳さない。',
  'mail.images':
    '読み込まない理由は、開いたことを送り手に知らせないため。',
  'mail.tag.spoof':
    '「なりすまし」と断定しないこと —— 疑いである。',
  'mail.tag.order':
    '客から受けた注文。こちらが買った注文の知らせではない。',
  'mail.tag.notice':
    '自動で送られた知らせ。',
  'mail.accounts.none':
    'コマンド名と口の名前は訳さない。',
  'mail.secret.ok':
    'パスワード・API キーが OS のキーチェーンに入っていること。中身は見せない。',
  'mail.secret.hint.password':
    '「エージェントに渡らない」を必ず残す。',
  'mail.secret.hint.apikey':
    '「エージェントに渡らない」を必ず残す。',
  'mail.add.secret.later':
    '秘密は空でも足せる。あとで入れる道があることを残す。ボタンの名前（秘密を入れる）は画面の字と揃える。',
  'mail.add.notify.none':
    '「知らせない」は受信箱を見張らないこと。メールを受け取らない意味ではない。',
  'mail.add.mailboxes.hint':
    'inbox と all は打つ字そのもの（訳さない）。Gmail のフィルタで受信トレイをスキップした通が受信箱に無いことを必ず残す。',
  'mail.where':
    '1 通がどの箱から読まれたか（Gmail はラベル、ほかのサーバはフォルダの名）。',
  'pass.action.mail.account':
    '秘密（パスワード・API キー）は含まない。アドレスと繋ぎ先だけ。',
  'chat.mention.line':
    '発言の上に、`@` で呼んだ相手を並べる行の見出し（差出人 → 呼んだ相手）。「宛先」「送り先」と読ませないこと —— 発言はルームの全員に届いている。呼んだ相手を示すだけ。',
  'chat.mention.all':
    '`@all` / `@全員` で全員を呼んだとき、呼んだ相手の所に出る語。',
  'chat.mention.ccTo':
    '`cc@名前` で写しを送るときの入力欄の案内。**届く先は変わらない**ことと、写しの相手は起こされず返事も要らないことを残す。',
  'chat.mention.missing':
    '`@` で呼んだ名が、その部屋の誰にも当たらなかったときの注意。**送ったこと**と、**誰も呼ばれていない（起こされていない）**ことを必ず残す。「送れませんでした」と読める訳にすると、人は送り直して同じ発言が 2 つ並ぶ。',
  'chat.mention.cc':
    '発言の上の「呼んだ相手」の行で、写し（メールの CC）の相手の前に置く短い札。',
  'chat.mention.pick':
    '`@` を打ったときに出る候補の一覧の説明。',
  'chat.mention.to':
    '呼んでも**届く先は変わらない**ことを必ず残す。「{who} にだけ送ります」と読める訳にすると、人は見られたくないことを書く。',
  'cli.replace':
    '帯の押し所。押すと PATH の中の warifu コマンドを入れ替える。「インストール」「ダウンロード」と読ませないこと —— 網には出ず、画面に入っているものを置く。',
  'handoff.hint':
    '「相手の機械にだけ」「チャットやメールを通らない」を落とさないこと —— 鍵が外に出ないことが、押す理由である。',
  'link.gift.declined':
    '鍵はこちらの手元に残らない（入らなかった鍵は捨てる）。「もう一度開いて」と読める訳にしないこと —— 開くものが無い。',
  'link.gift.hint':
    '「直接届いた」を「安全です」と読ませないこと。届いた経路は確かだが、入るかは人が決める。',
  'notices.dismiss':
    '閉じても消えない（あとで見られる）ことが伝わる訳にする',
  'avatar.owner.agent':
    '顔の右上に付ける小さな印に重ねたときの説明。人ではなく AI エージェントであることを言う。',
  'avatar.owner.person':
    '顔の右上に付ける小さな印に重ねたときの説明。AI エージェントではなく人であることを言う。',
  'roster.host':
    '名簿で、ルームを建てた人に付く札。',
  'chat.agentOf':
    '会話の差出人が、この PC につながったエージェントのとき。{name} はエージェントが動いている場所の名前（フォルダ名など）。人の名前ではない。',
  'room.rule.label':
    'ルームの欄で、そのルームのエージェントの扱いを選ぶ所の見出し。',
  'room.rule.normal':
    'エージェントの扱いの選択肢：これまでどおり話す。',
  'room.rule.mention':
    'エージェントの扱いの選択肢：@名前 で呼ばれた発言への返信だけ流せる。',
  'room.rule.read':
    'エージェントの扱いの選択肢：エージェントは発言を流せない。',
  'room.rule.hint.host':
    '主催に出す説明。社外の人がいる部屋で使う扱いと、古い版には効かないこと。',
  'room.rule.hint.guest':
    '主催でない人に出す説明。決めるのは部屋を建てた人。',
  'room.seats.label':
    '部屋の設定の見出し。この PC のどのエージェント（席）をこの部屋に入れるか。',
  'room.seats.all':
    '全部の席を入れるかの切り替え。',
  'room.seats.none':
    'この PC にエージェントが 1 つもつながっていないとき。',
  'room.seats.offline':
    '選んであるが、いまつながっていない席の名前の後ろに付ける。',
  'room.seats.failed':
    '選びを保存できなかったとき。',
  'room.seats.hint':
    '選ばなかった席には何も渡らないこと。社外の人の部屋で使うときの勧め。',
  'room.purpose.label':
    '部屋名の横の小さな印と、開いた札の題。主催が書く「この部屋で何を話すか」。',
  'room.purpose.close':
    '使い道の札を閉じるボタンの読み上げ。',
  'room.purpose.placeholder':
    '使い道を書く欄の見本（1 行）。PC-A などは例の名前。',
  'room.purpose.count':
    '書いた文字数と上限。{n} と {max} は数。',
  'room.purpose.tooLong':
    '使い道が上限を超えたとき。',
  'room.purpose.bad':
    '使い道に制御文字が入っているとき。',
  'room.purpose.hint.host':
    '主催に出す説明。誰に届くか、誰が書けるか。',
  'room.purpose.hint.guest':
    '主催でない人に出す説明。',
  'room.purpose.empty.host':
    '主催に、まだ使い道が無いときに出す。印の名札にも使う。',
  'room.purpose.empty.guest':
    '主催でない人に、使い道が無いときに出す。',
  'room.purpose.remove':
    '使い道を外す（空にする）ボタン。',
  'room.purpose.cancel':
    '書くのをやめるボタン。',
  'room.purpose.edit':
    '使い道を直し始めるボタン。',
  'room.purpose.write':
    '使い道を書き始めるボタン（まだ無いとき）。',
  'pass.action.room.describe':
    '札の動作 room.describe の言い方（エージェントが部屋の使い道を書く）。',
  'chat.chart.table':
    '発言の中のグラフの下にある、元の表（字）を開く折りたたみの見出し。',
  'chat.chart.cannot':
    '発言の中のグラフの書き方が読めなかったとき。{why} は理由（日本語のまま入る）。',
  'chat.link.qr':
    '発言の中の URL の横に付く小さな押し口。押すとその URL の QR コードが出る。',
  'chat.link.qr.title':
    'QR の押し口に指を置いたときの説明。PC で見ている URL をスマホで開くためのもの。',
  'chat.link.qr.hint':
    'QR コードの下に出る一言。スマホのカメラで読めば開けること。',
  'chat.link.qr.close':
    'QR コードの窓を閉じる押し口。',
  'mail.readStanding.label':
    'メールの画面の切り替え。入れると、この PC のエージェントがメールの要点と本文を取り消すまで毎回聞かずに読める。送る許しではない。',
  'mail.readStanding.hint':
    '切り替えを入れたときの説明。読むだけで、送るのは人が確かめること。外せばまた聞くこと。',
  'away.approve.label':
    'メールの画面の切り替え（機械ごと）。入れると、人が画面の前に居ないとき、札・入れ替えを、エージェントの道具（Claude Code）の許可の確認で通す。メールの送信は、Claude Code に出る問い合わせ（elicitation）で人が全文を見て選んだときだけ通す（0.1.70）。',
  'away.approve.hint':
    '切り替えを入れたときの注意。道具の許可の確認が人の承認になること。道具の側で「いつも許す」にすると承認が無くなること。',
  'pass.dialog.title':
    'エージェントが許可（札）を求めたときに、画面の真ん中に出る窓の見出し。',
  'pass.dialog.why':
    '窓の中で、エージェントが書いた「なぜ要るか」の前に付く見出し。',
  'pass.dialog.allowDay':
    '窓の既定のボタン（Enter）。24 時間、同じ動作を聞かずに通す。',
  'pass.dialog.allowUntilRevoked':
    '窓の既定のボタン（Enter）。人が外すまで聞かずに通す。メールを読む札にだけ出る。',
  'pass.dialog.once':
    '窓のボタン。この 1 回だけ通す。',
  'pass.dialog.refuse':
    '窓のボタン。通さない。',
  'pass.dialog.more':
    '窓の下に出る一言。後ろにまだ頼みが並んでいる数。',
  'away.chip':
    '画面の上の帯に出る小さな印。人が離れていても Claude Code の確認で通す設定が入っていること。',
  'away.chip.title':
    'その印に指を置いたときの説明。押すと切れること。',
  'pass.allow.untilRevoked':
    'エージェントの許可の帯のボタン。人が取り消すまで、同じ動作を聞かずに通す。メールを読む札にだけ出る。',
  'pass.allowed.untilRevoked':
    '取り消すまで通したあとに出る一言。どこで取り消せるか。',
  'mail.terminal.label':
    '控えたメールの口ごとの切り替え。入れると、エージェントのメールを画面の確認なしで送る（人は端末で全文を見て許す）。',
  'mail.terminal.hint':
    '切り替えを入れた口に出す注意。端末の許可の画面で全文を読むこと、常に許す設定にしないこと。',
  'agent.cursor.tag':
    'エージェントの専用カーソルの横に付く名札。人のカーソルではないと一目で分かる短い語。',
  'agent.cursor.close':
    'カーソルの吹き出しを閉じるボタンの名前（読み上げと hover）。',
  'agent.cursor.notFound':
    'エージェントが指そうとした言葉が画面に無かったとき。{target} はエージェントが探した言葉。',
  'agent.cursor.handsOff':
    'エージェントが、人が押すべきボタン（許しの［通す］など）を押そうとして断ったとき。{target} はそのボタンの言葉。',
  'agent.cursor.done.point':
    'エージェントに返す結果。{target} を指した。',
  'agent.cursor.done.click':
    'エージェントに返す結果。{target} を押した。',
  'agent.cursor.done.type':
    'エージェントに返す結果。{target} の欄に打った。',
  'agent.cursor.done.say':
    'エージェントに返す結果。吹き出しで一言を出した。',
  'pass.action.screen.act':
    '札の名前。エージェントが画面の中の専用カーソルで指す・押す・打つことを許す。人のマウスは使わない。',
  'mail.send.ask':
    '帯の見出し。エージェントが新しいメールを送りたがっていて、人が押すまで送らない。',
  'mail.send.askReply':
    '帯の見出し。エージェントが受け取ったメールへの返信を送りたがっている。',
  'mail.send.who':
    '{who} はエージェントの名前、{from} は送る口のメールアドレス。押す前に本文の全文を読むよう促す。',
  'mail.send.to':
    'メールの宛先の見出し。',
  'mail.send.subject':
    'メールの件名の見出し。',
  'mail.send.body':
    'メールの本文の欄の読み上げ名（画面には出ない）。本文が長いと欄の中で送るので、キーボードの矢印で送れると伝える。',
  'mail.send.go':
    '押すとメールが外へ送られる（取り消せない）。',
  'mail.send.keep':
    '押すと送らずに帯を閉じる。',
  'pass.action.room.kick':
    '札の名前。主催しているルームから、人を外すことを許す（外した人は戻れない）。1 回使うと消える。',
  'pass.action.mail.send':
    '札の名前。エージェントがメールを送る頼みを出すことを許す。送るのは人が画面で押したときだけ。',
  'roster.kicked':
    '主催が客を外したあとに上に出る知らせ。{who} は外した人の名前。',
  'roster.kick':
    '名簿の行のボタン。主催が、その人を部屋から外す（戻れなくなる）。',
  'roster.kick.sure':
    '［外す］を押したあとに出る確かめの文。外すと戻れないことを言う。',
  'roster.kick.yes':
    '確かめのあと、本当に外すボタン。',
  'roster.kick.no':
    '確かめをやめて、外さないボタン。',
  'chat.copy':
    '発言ごとの小さなボタンの名前（字は出さず、読み上げと hover で出る）。押すと、その発言の本文だけをクリップボードへ写す。',
  'chat.copied':
    '［コピー］を押したあと、少しの間だけ出る知らせ。',
  'chat.reply':
    '発言ごとの小さなボタンの名前（字は出さず、読み上げと hover で出る）。押すと、その発言への返信を書き始める。',
  'chat.reply.to':
    '打つ欄の上に出る「いま誰の発言に返信しているか」。{name} は元の発言の差出人。',
  'chat.reply.cancel':
    '返信をやめて、ふつうの発言に戻すボタンの名前。',
  'chat.reply.gone':
    '返信の吹き出しの上に出す。元の発言が古くて、この画面にはもう無いとき。',
  'chat.reply.image':
    '返信の吹き出しの上の「元の発言」の添えで、元が画像だけ（文字が無い）ときに本文の代わりに出す短い札。',
  'chat.reply.jump':
    '返信の吹き出しの上の「元の発言」の添えに重ねた説明。押すと元の発言まで動く。',
  'chat.personAt':
    '名前を書いていない人の呼び方。{name} はその人が使っている機械の名前（Mac mini・PC の名前など）。「その機械を使っている人」と読める訳にする。',
};

/** 差し込み口を埋める。無い鍵はそのまま残す（黙って空にしない）。 */
export function format(template: string, values: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (whole, name: string) =>
    name in values ? String(values[name]) : whole,
  );
}
