package org.guardedsleep.app.fixtures

import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.TurnServerEntry

/** A saved connection as the screens list it, with the id given as plain text. */
fun ConnectionUi(id: String, name: String?, isDefault: Boolean, selected: Boolean) =
    ConnectionUi(ConnectionId(id), name, isDefault, selected)

/** [AppController.setTurnServer] with the three fields as the user types them. */
fun AppController.setTurnServer(url: String, username: String, password: String) =
    setTurnServer(TurnServerEntry(url, username, password))
