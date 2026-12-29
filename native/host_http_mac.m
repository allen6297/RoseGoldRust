#import <Foundation/Foundation.h>
#include "host_http.h"

#include <stdlib.h>
#include <string.h>

static char *rg_http_strdup(const char *s) {
    size_t n;
    char *out;
    if (s == NULL) {
        s = "";
    }
    n = strlen(s);
    out = (char *) malloc(n + 1);
    if (out == NULL) {
        return NULL;
    }
    memcpy(out, s, n + 1);
    return out;
}

static void rg_http_set_error(RGHttpResult *out, const char *msg) {
    out->status = 0;
    out->error = rg_http_strdup(msg != NULL ? msg : "http: request failed");
}

void rg_http_exchange(
    const char *method,
    const char *url,
    const char *header_lines,
    const unsigned char *body,
    size_t body_len,
    int timeout_ms,
    RGHttpResult *out
) {
    if (out == NULL) {
        return;
    }
    memset(out, 0, sizeof(*out));
    if (method == NULL || url == NULL) {
        rg_http_set_error(out, "http: invalid request");
        return;
    }
    if (timeout_ms <= 0) {
        timeout_ms = 30000;
    }

    @autoreleasepool {
        NSString *urlText = [NSString stringWithUTF8String:url];
        NSURL *nsurl = urlText != nil ? [NSURL URLWithString:urlText] : nil;
        if (nsurl == nil) {
            rg_http_set_error(out, "http: invalid URL");
            return;
        }
        NSMutableURLRequest *req = [NSMutableURLRequest requestWithURL:nsurl];
        req.HTTPMethod = [NSString stringWithUTF8String:method];
        req.timeoutInterval = ((NSTimeInterval) timeout_ms) / 1000.0;
        req.HTTPShouldHandleCookies = NO;
        if (header_lines != NULL && header_lines[0] != '\0') {
            NSString *all = [NSString stringWithUTF8String:header_lines];
            NSArray<NSString *> *lines = [all componentsSeparatedByString:@"\n"];
            for (NSString *line in lines) {
                if (line.length == 0) {
                    continue;
                }
                NSRange colon = [line rangeOfString:@":"];
                if (colon.location == NSNotFound) {
                    continue;
                }
                NSString *name = [[line substringToIndex:colon.location]
                    stringByTrimmingCharactersInSet:[NSCharacterSet whitespaceCharacterSet]];
                NSString *value = [[line substringFromIndex:colon.location + 1]
                    stringByTrimmingCharactersInSet:[NSCharacterSet whitespaceCharacterSet]];
                if (name.length > 0) {
                    [req setValue:value forHTTPHeaderField:name];
                }
            }
        }
        if (body != NULL && body_len > 0) {
            req.HTTPBody = [NSData dataWithBytes:body length:body_len];
        }

        dispatch_semaphore_t sem = dispatch_semaphore_create(0);
        __block NSData *gotData = nil;
        __block NSURLResponse *gotResp = nil;
        __block NSError *gotErr = nil;
        NSURLSessionConfiguration *cfg = [NSURLSessionConfiguration ephemeralSessionConfiguration];
        cfg.timeoutIntervalForRequest = req.timeoutInterval;
        cfg.timeoutIntervalForResource = req.timeoutInterval;
        NSURLSession *session = [NSURLSession sessionWithConfiguration:cfg];
        NSURLSessionDataTask *task = [session
            dataTaskWithRequest:req
            completionHandler:^(NSData *data, NSURLResponse *resp, NSError *error) {
                gotData = data;
                gotResp = resp;
                gotErr = error;
                dispatch_semaphore_signal(sem);
            }];
        [task resume];
        dispatch_semaphore_wait(sem, DISPATCH_TIME_FOREVER);
        [session finishTasksAndInvalidate];

        if (gotErr != nil) {
            NSString *desc = gotErr.localizedDescription;
            if (gotErr.code == NSURLErrorTimedOut) {
                rg_http_set_error(out, "http: timeout");
            } else if (gotErr.code == NSURLErrorServerCertificateUntrusted
                    || gotErr.code == NSURLErrorSecureConnectionFailed
                    || gotErr.code == NSURLErrorServerCertificateHasBadDate
                    || gotErr.code == NSURLErrorServerCertificateHasUnknownRoot
                    || gotErr.code == NSURLErrorClientCertificateRejected) {
                rg_http_set_error(out, "http: TLS certificate verification failed");
            } else if (desc != nil) {
                char buf[512];
                snprintf(buf, sizeof(buf), "http: %s", desc.UTF8String != NULL ? desc.UTF8String : "request failed");
                rg_http_set_error(out, buf);
            } else {
                rg_http_set_error(out, "http: request failed");
            }
            return;
        }
        if (![gotResp isKindOfClass:[NSHTTPURLResponse class]]) {
            rg_http_set_error(out, "http: invalid response");
            return;
        }
        NSHTTPURLResponse *http = (NSHTTPURLResponse *) gotResp;
        out->status = (int) http.statusCode;
        NSMutableString *joined = [NSMutableString string];
        NSDictionary *fields = http.allHeaderFields;
        for (id key in fields) {
            NSString *name = [[key description] lowercaseString];
            NSString *value = [[fields[key] description] stringByReplacingOccurrencesOfString:@"\r" withString:@""];
            value = [value stringByReplacingOccurrencesOfString:@"\n" withString:@" "];
            [joined appendFormat:@"%@: %@\n", name, value];
        }
        out->headers = rg_http_strdup(joined.UTF8String != NULL ? joined.UTF8String : "");
        if (gotData != nil && gotData.length > 0) {
            if (gotData.length > 32u * 1024u * 1024u) {
                rg_http_set_error(out, "http: response too large");
                return;
            }
            out->body_len = (size_t) gotData.length;
            out->body = (unsigned char *) malloc(out->body_len);
            if (out->body == NULL) {
                rg_http_set_error(out, "http: out of memory");
                return;
            }
            memcpy(out->body, gotData.bytes, out->body_len);
        } else {
            out->body = (unsigned char *) malloc(1);
            out->body_len = 0;
        }
        if (out->headers == NULL) {
            rg_http_set_error(out, "http: out of memory");
        }
    }
}

void rg_http_result_free(RGHttpResult *out) {
    if (out == NULL) {
        return;
    }
    free(out->headers);
    free(out->body);
    free(out->error);
    memset(out, 0, sizeof(*out));
}
