/*
    dMMMMMP dMP    dMP dMP dMMMMb  dMMMMMP dMMMMb  dMP    .aMMMb  dMP dMP 
   dMP     dMP    dMP.dMP dMP VMP dMP     dMP.dMP dMP    dMP"dMP dMP.dMP  
  dMMMP   dMP     VMMMMP dMP dMP dMMMP   dMMMMP" dMP    dMP dMP  VMMMMP   
 dMP     dMP    dA .dMP dMP.aMP dMP     dMP     dMP    dMP.aMP dA .dMP    
dMP     dMMMMMP VMMMP" dMMMMP" dMMMMMP dMP     dMMMMMP VMMMP"  VMMMP"     
*/

// im sorry, but its shit...
pub const MOD_FILE: &str = r#"
from inline import InlineCall


# _cmd is required for command functions
async def command_cmd(self):
    await self.client.unblock_user("spambot")        # use pyrogram client
    await self.message.delete()
    inline = self.client.inline
    await inline.say(                                # say with inline bot
        client=self.client,                          # pyrogram reply
        message=self.message,                        # your message object
        text="inline the easy!",                     # message text
        buttons=[
            [                                        # row. btn | btn | btn
                {
                    "text": "test",                  # the button name
                    "callback": bot_reply,           # your handler. callable function
                    "params": {                      # function params
                        "text": "inline is easy"     # key: value
                    }
                }
            ]
        ]
    )


# your handler
async def bot_reply(call: InlineCall, text: str):    # InlineCall, "inline is easy"
    await call.answer(text)                          # return answer
"#;
